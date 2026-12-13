//! Object destruction and viewer allocation. Adjustor thunks keep the original
//! flag word on indirect calls, even when the direct destructor consumes one byte.
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn free_if_requested(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
        let heap = e.mem.u32(router + 16);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(heap, 8, &args![this, size]);
    }
    this
}
fn destroy_sized(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
    destructor: u32,
    delete: u32,
    size: u32,
) -> Ptr {
    e.call(destructor, &args![this]);
    if flags & 1 != 0 {
        e.call(delete, &args![this, size]);
    }
    this
}

// Typed from 00ca9b10
pub fn bhkmalleableconstraint_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00cd_f7a0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00cc9d80
pub fn bhkmoppbvtreeshape_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d5_4960, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00c7e970
pub fn bhkragdollcontroller_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00c7_dc40, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00ca40f0
pub fn hkpackednitristripsshape_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00ca_3b90, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfea70
pub fn hkaanimationbindingclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00df_e9e0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfe940
pub fn hkaanimationcontainerclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00df_e720, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfe6b0
pub fn hkaanimationpreviewcolorclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e4_1e20, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfe4b0
pub fn hkafootstepanalysisinfoclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e4_0fd0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfe3e0
pub fn hkainterleaveduncompressedanimationclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00df_e360, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00ce29b0
pub fn hkaragdollinstance_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00ce_2600, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d46cc0
pub fn hkarraystreamwriter_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d4_6c30, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00ce4ab0
pub fn hkaskeletonmapper_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00ce_29e0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfb8e0
pub fn hkasplinecompressedanimationclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e3_45a0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfb7b0
pub fn hkawaveletcompressedanimationclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00df_b720, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dbd7f0
pub fn hkbinarypackfilewriter_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00db_c6e0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00da33d0
pub fn hkbsdsocket_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00da_3080, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d2bca0
pub fn hkbufferedstreamreader_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d2_bc70, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d27570
pub fn hkbufferedstreamwriter_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d2_7520, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dca720
pub fn hkdataobjectdict_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00dc_a6b0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dcb960
pub fn hkdataobjectdict_deleting_destructor_ov2(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00dc_b890, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dcc100
pub fn hkdataobjectdict_deleting_destructor_ov3(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00dc_bfc0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dbc640
pub fn hkdataobjectnative_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00db_b3f0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00c99fb0
pub fn hkdebugdisplay_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00c9_9f10, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d2d3b0
pub fn hkcpujobthreadpool_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d2_cf00, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d2b710
pub fn hkdefaulterror_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d2_b6b0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d58ce0
pub fn hkdisplaysphere_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00da_2560, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d7f060
pub fn hkgpconvexhull_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d7_6940, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e24f70
pub fn hkgpmesh_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e1_8a50, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dcca30
pub fn hkistream_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00dc_c160, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00da0860
pub fn hklocalframeclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00df_67d0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e014d0
pub fn hkmemorymeshshapeclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e4_a460, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e05bf0
pub fn hkmemorystreamreader_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e0_5bb0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfe050
pub fn hkmonitorstreamanalyzerclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00df_dfe0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dc0f80
pub fn hknativepackfileutils_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00dc_0f20, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e049d0
pub fn hkobjectcopier_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e0_3160, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00cc07f0
pub fn hkostream_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00cc_0780, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00cf2f60
pub fn hkpaabbphantom_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00cf_2bf0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dbe760
pub fn hkpackfilewriter_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00db_df60, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d54150
pub fn hkpballsocketchaindata_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d5_3e30, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d97100
pub fn hkpbroadphase_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d9_70c0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d6ada0
pub fn hkpbroadphaseviewer_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d6_ac40, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00cbc520
pub fn hkpcharacterstatemanager_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00cb_c4a0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dd0630
pub fn hkpconstraintchaininstance_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00dd_05c0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d88000
pub fn hkpconstraintcollisionfilter_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00d8_7bf0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00cf4160
pub fn hkpconstraintinstance_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00cf_40b0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d69af0
pub fn hkpconstraintviewer_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d6_9920, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dffd50
pub fn hkpconvexpiecestreamdataclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00df_fca0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e00e40
pub fn hkpconvexverticesconnectivityclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e0_0dd0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00c9d160
pub fn hkpentity_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d1_dff0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00c9d460
pub fn hkpentity_deleting_destructor_ov2(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00c9_d3b0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00c9d490
pub fn hkpentity_deleting_destructor_ov3(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00c9_cf60, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dff810
pub fn hkpdisplaybindingdataclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00df_f6a0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dff840
pub fn hkpdisplaybindingdataclass_deleting_destructor_ov2(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00df_f730, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d516f0
pub fn hkpgenericconstraintdata_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d5_0c50, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00cc0dd0
pub fn hkphavoksnapshot_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00cc_0ae0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e02e40
pub fn hkplatformobjectwriter_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e0_2c70, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00cb9220
pub fn hkplimitedhingeconstraintdata_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00cb_8b40, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e00070
pub fn hkplinearparametriccurveclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e0_0000, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e00990
pub fn hkplinearparametriccurveclass_deleting_destructor_ov2(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e4_8740, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e01010
pub fn hkplinearparametriccurveclass_deleting_destructor_ov3(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e4_90d0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e02090
pub fn hkplinearparametriccurveclass_deleting_destructor_ov4(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e0_1f70, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e02230
pub fn hkplinearparametriccurveclass_deleting_destructor_ov5(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e0_21d0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e02430
pub fn hkplinearparametriccurveclass_deleting_destructor_ov6(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e0_23c0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e05090
pub fn hkplinearparametriccurveclass_deleting_destructor_ov7(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e0_4f80, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e05970
pub fn hkplinearparametriccurveclass_deleting_destructor_ov8(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e0_57c0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e09640
pub fn hkplinearparametriccurveclass_deleting_destructor_ov9(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e0_9450, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e34920
pub fn hkplinearparametriccurveclass_deleting_destructor_ov10(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e3_4820, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e41050
pub fn hkplinearparametriccurveclass_deleting_destructor_ov11(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e4_0cb0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e46750
pub fn hkplinearparametriccurveclass_deleting_destructor_ov12(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e4_66e0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d6a8b0
pub fn hkpmidphaseviewer_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d6_a750, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d2f430
pub fn hkpmoppagent_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d2_f380, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d54930
pub fn hkpmoppbvtreeshape_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d5_43e0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dd5de0
pub fn hkpmoppcachedshapemediator_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00dd_5d90, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e066c0
pub fn hkpmoppcodegenerator_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e0_6650, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e473c0
pub fn hkpmountedballgun_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e4_7020, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d04320
pub fn hkpmultithreadedsimulation_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d0_2da0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d4c8e0
pub fn hkpphysicsdata_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00dc_ecc0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d48370
pub fn hkpphysicsdataclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d4_c250, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d06c00
pub fn hkpphysicssystem_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d0_6640, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00deef10
pub fn hkppointtopathconstraintdata_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00de_e7d0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e3c210
pub fn hkppoweredchaindata_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e3_b9a0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfc540
pub fn hkppoweredchainmapperclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e3_ad80, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d4ffd0
pub fn hkpprismaticconstraintdata_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d4_f8d0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e450c0
pub fn hkpprojectilegun_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e4_4e70, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e450f0
pub fn hkpprojectilegun_deleting_destructor_ov2(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e4_5040, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dd9580
pub fn hkprocessfactory_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00dd_94c0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d262e0
pub fn hkpsampledheightfieldshape_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00d2_4660,
        super::fields::object_reset_word_ov4(e, this)
    );
    free_if_requested(e, this, flags)
}

// Typed from 00dff080
pub fn hkpserializeddisplaymarkerlistclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00df_f010, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfc490
pub fn hkpserializeddisplayrbtransformsclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e3_a3d0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e008e0
pub fn hkpshapeinfoclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e0_0830, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00c9eb00
pub fn hkpshapephantom_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d0_8130, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00cfdae0
pub fn hkpsimpleconstraintcontactmgr_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00cf_da50, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00cfdb10
pub fn hkpsimpleconstraintcontactmgr_deleting_destructor_ov2(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00cf_d720, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d1f9c0
pub fn hkpsimpleshapephantom_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d1_f780, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d078e0
pub fn hkpsimulationisland_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d0_7720, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d65220
pub fn hkpsimulationislandviewer_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d6_4ae0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d4de00
pub fn hkpspringaction_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00cf_4de0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e3b4a0
pub fn hkpstiffspringchaindata_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e3_b0a0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d4ad20
pub fn hkpstorageextendedmeshshape_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00d4_ac70, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d4aec0
pub fn hkpstorageextendedmeshshape_deleting_destructor_ov2(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00d4_9cb0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d4b120
pub fn hkpstorageextendedmeshshape_deleting_destructor_ov3(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00d4_af60, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d4bd30
pub fn hkpstoragemeshshape_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d4_bc00, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d49630
pub fn hkpstoragesampledheightfieldshapeclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00d4_96d0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfc330
pub fn hkptyremarksinfoclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e3_a360, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfc1e0
pub fn hkpvehicledataclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00df_c150, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfbff0
pub fn hkpvehicledefaultsuspensionclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00df_bf70, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfedb0
pub fn hkpvehicledefaulttransmissionclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00df_ed30, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfbe50
pub fn hkpvehicleinstanceclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e3_8bf0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfbd80
pub fn hkpvehiclelinearcastwheelcollideclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e3_6b80, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfeb80
pub fn hkpvehicleraycastbatchingmanagerclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e4_2740, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfeb10
pub fn hkpvehicleraycastwheelcollideclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e4_1fc0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d62ec0
pub fn hkpweldingviewer_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d6_2720, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e2f210
pub fn hkresourcehandle_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e2_ea40, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e2f240
pub fn hkresourcehandle_deleting_destructor_ov2(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e2_ec00, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00ddc840
pub fn hkstatisticsprocess_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00dd_c0b0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d2be00
pub fn hkstdiostreamreader_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d2_bda0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d2bfd0
pub fn hkstdiostreamwriter_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d2_bfb0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00ddfb40
pub fn hkstreamstatisticscollector_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00dd_f240, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dba580
pub fn hkversionpatchmanager_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00db_85e0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00cd1e40
pub fn hkvisualdebugger_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00cd_1970, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e3f8a0
pub fn hkxenvironment_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e3_f820, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfd9e0
pub fn hkxmaterialclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e3_f110, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e4af10
pub fn hkxmaterialshaderset_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e4_ae90, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e4ae20
pub fn hkxmesh_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e4_ad10, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfd8d0
pub fn hkxnodeclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e3_eaa0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfd900
pub fn hkxnodeclass_deleting_destructor_ov2(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e3_ed80, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e01dd0
pub fn hkxnodeselectionsetclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e0_1d40, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e01ca0
pub fn hkxsceneclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e4_a750, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e01be0
pub fn hkxskinbindingclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e0_1b30, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e01ac0
pub fn hkxsparselyanimatedboolclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e0_1a50, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfdc10
pub fn hkxsparselyanimatedenumclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00df_db90, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dfdcf0
pub fn hkxsparselyanimatedenumclass_deleting_destructor_ov2(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00df_dc40, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e019a0
pub fn hkxsparselyanimatedstringclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.call(0x00e0_1900, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e017a0
pub fn hkxtextureinplaceclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e0_1750, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e3e7b0
pub fn hkxvertexbuffer_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e3_e760, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00c9e1b0
pub fn object_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00c9_db80, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00cb17b0
pub fn object_deleting_destructor_ov2(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00cc_00e0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00cd2900
pub fn object_deleting_destructor_ov3(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00cd_2690, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00cf5890
pub fn object_deleting_destructor_ov4(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00cf_5750, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00cfa7a0
pub fn object_deleting_destructor_ov5(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00cf_86d0,
        super::fields::object_reset_word_ov2(e, this)
    );
    free_if_requested(e, this, flags)
}

// Typed from 00cfcc30
pub fn object_deleting_destructor_ov6(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00cf_c590,
        super::fields::object_reset_word_ov3(e, this)
    );
    free_if_requested(e, this, flags)
}

// Typed from 00d07070
pub fn object_deleting_destructor_ov7(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d0_6f70, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d0a240
pub fn object_deleting_destructor_ov8(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d0_8e80, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d0adc0
pub fn object_deleting_destructor_ov9(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d0_a4f0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d0bbf0
pub fn object_deleting_destructor_ov10(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d0_bb20, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d26880
pub fn object_deleting_destructor_ov11(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d2_6760, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d4be00
pub fn object_deleting_destructor_ov12(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d4_b400, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d4d950
pub fn object_deleting_destructor_ov13(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d2_b2b0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d57120
pub fn object_deleting_destructor_ov14(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d5_6e00, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d5e850
pub fn object_deleting_destructor_ov15(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d5_e7c0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d61260
pub fn object_deleting_destructor_ov16(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d6_10e0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d63250
pub fn object_deleting_destructor_ov17(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d6_2fe0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d63450
pub fn object_deleting_destructor_ov18(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d6_3340, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d63e10
pub fn object_deleting_destructor_ov19(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d6_3cb0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d649c0
pub fn object_deleting_destructor_ov20(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d6_48c0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d66220
pub fn object_deleting_destructor_ov21(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d6_6080, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d66b60
pub fn object_deleting_destructor_ov22(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d6_6490, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d66f00
pub fn object_deleting_destructor_ov23(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d6_6cd0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d67930
pub fn object_deleting_destructor_ov24(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d6_7250, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d68230
pub fn object_deleting_destructor_ov25(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d6_7fa0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d68740
pub fn object_deleting_destructor_ov26(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d6_8350, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d68910
pub fn object_deleting_destructor_ov27(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00de_2a40, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d691d0
pub fn object_deleting_destructor_ov28(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d6_90d0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d6a1f0
pub fn object_deleting_destructor_ov29(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d6_a0a0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d9ee20
pub fn object_deleting_destructor_ov30(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d0_b0d0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00d9fc70
pub fn object_deleting_destructor_ov31(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00d9_fb30,
        super::fields::object_reset_word_ov5(e, this)
    );
    free_if_requested(e, this, flags)
}

// Typed from 00da2d70
pub fn object_deleting_destructor_ov32(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00da_2930, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dcd480
pub fn object_deleting_destructor_ov33(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d4_bd60, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dd55a0
pub fn object_deleting_destructor_ov34(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00dd_51d0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dd9210
pub fn object_deleting_destructor_ov35(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00dd_91f0, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00dda660
pub fn object_deleting_destructor_ov36(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00dd_9d20, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00ddabb0
pub fn object_deleting_destructor_ov37(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00d6_0590, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00ddbed0
pub fn object_deleting_destructor_ov38(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00dd_b670, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00ddcc10
pub fn object_deleting_destructor_ov39(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00dd_cb50, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00ddcd70
pub fn object_deleting_destructor_ov40(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00dd_cc60, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00def500
pub fn object_deleting_destructor_ov41(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00de_f160, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00e3deb0
pub fn object_deleting_destructor_ov42(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00e3_dc50, &args![this]);
    free_if_requested(e, this, flags)
}

// Typed from 00ca4510
pub fn object_delete_from_offset_16(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(0x00ca_4a90, &args![this.addr().wrapping_sub(0x10), flags])
        .u32()
}

// Typed from 00d6ad70
pub fn hkpbroadphaseviewer_delete_from_offset_32(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00d6_ada0,hkpbroadphaseviewer_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d6ad80
pub fn hkpbroadphaseviewer_delete_from_offset_8(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d6_ada0,hkpbroadphaseviewer_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d6ad90
pub fn hkpbroadphaseviewer_delete_from_offset_40(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x28));
    typed_call!(FAMILY,0x00d6_ada0,hkpbroadphaseviewer_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00dffb30
pub fn hkpconstrainedsystemfilter_delete_from_offset_8(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    e.call(0x00df_fb00, &args![this.addr().wrapping_sub(0x8), flags])
        .u32()
}

// Typed from 00dffb50
pub fn hkpconstrainedsystemfilter_delete_from_offset_16(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    e.call(0x00df_fb00, &args![this.addr().wrapping_sub(0x10), flags])
        .u32()
}

// Typed from 00dffb40
pub fn hkpconstrainedsystemfilterclass_delete_from_offset_12(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    e.call(0x00df_fb00, &args![this.addr().wrapping_sub(0xc), flags])
        .u32()
}

// Typed from 00d87fc0
pub fn hkpconstraintcollisionfilter_delete_from_offset_20(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x14));
    typed_call!(FAMILY,0x00d8_8000,hkpconstraintcollisionfilter_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d87fd0
pub fn hkpconstraintcollisionfilter_delete_from_offset_8(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d8_8000,hkpconstraintcollisionfilter_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d87fe0
pub fn hkpconstraintcollisionfilter_delete_from_offset_12(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0xc));
    typed_call!(FAMILY,0x00d8_8000,hkpconstraintcollisionfilter_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d87ff0
pub fn hkpconstraintcollisionfilter_delete_from_offset_16(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x10));
    typed_call!(FAMILY,0x00d8_8000,hkpconstraintcollisionfilter_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d69ac0
pub fn hkpconstraintviewer_delete_from_offset_32(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00d6_9af0,hkpconstraintviewer_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d69ad0
pub fn hkpconstraintviewer_delete_from_offset_8(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d6_9af0,hkpconstraintviewer_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d69ae0
pub fn hkpconstraintviewer_delete_from_offset_40(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x28));
    typed_call!(FAMILY,0x00d6_9af0,hkpconstraintviewer_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00dff960
pub fn hkpdisableentitycollisionfilter_delete_from_offset_8(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    e.call(0x00df_f930, &args![this.addr().wrapping_sub(0x8), flags])
        .u32()
}

// Typed from 00dff980
pub fn hkpdisableentitycollisionfilter_delete_from_offset_16(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    e.call(0x00df_f930, &args![this.addr().wrapping_sub(0x10), flags])
        .u32()
}

// Typed from 00dff970
pub fn hkpdisableentitycollisionfilterclass_delete_from_offset_12(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    e.call(0x00df_f930, &args![this.addr().wrapping_sub(0xc), flags])
        .u32()
}

// Typed from 00e00980
pub fn hkplinearparametriccurveclass_delete_from_offset_8(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00e0_0990,hkplinearparametriccurveclass_deleting_destructor_ov2(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00e01040
pub fn hkplinearparametriccurveclass_delete_from_offset_16(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x10));
    typed_call!(FAMILY,0x00e0_1010,hkplinearparametriccurveclass_deleting_destructor_ov3(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d6a880
pub fn hkpmidphaseviewer_delete_from_offset_32(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00d6_a8b0,hkpmidphaseviewer_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d6a890
pub fn hkpmidphaseviewer_delete_from_offset_8(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d6_a8b0,hkpmidphaseviewer_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d6a8a0
pub fn hkpmidphaseviewer_delete_from_offset_40(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x28));
    typed_call!(FAMILY,0x00d6_a8b0,hkpmidphaseviewer_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00e450a0
pub fn hkpprojectilegun_delete_from_offset_8(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00e4_50c0,hkpprojectilegun_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d651f0
pub fn hkpsimulationislandviewer_delete_from_offset_32(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00d6_5220,hkpsimulationislandviewer_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d65200
pub fn hkpsimulationislandviewer_delete_from_offset_8(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d6_5220,hkpsimulationislandviewer_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d65210
pub fn hkpsimulationislandviewer_delete_from_offset_40(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x28));
    typed_call!(FAMILY,0x00d6_5220,hkpsimulationislandviewer_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d4ad50
pub fn hkpstorageextendedmeshshape_delete_from_offset_16(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x10));
    typed_call!(FAMILY,0x00d4_aec0,hkpstorageextendedmeshshape_deleting_destructor_ov2(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d68710
pub fn hkptoicontactpointviewer_delete_from_offset_32(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00d6_8740,object_deleting_destructor_ov26(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d68720
pub fn hkptoicontactpointviewer_delete_from_offset_8(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d6_8740,object_deleting_destructor_ov26(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d62e90
pub fn hkpweldingviewer_delete_from_offset_32(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00d6_2ec0,hkpweldingviewer_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d62ea0
pub fn hkpweldingviewer_delete_from_offset_8(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d6_2ec0,hkpweldingviewer_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d62eb0
pub fn hkpweldingviewer_delete_from_offset_40(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x28));
    typed_call!(FAMILY,0x00d6_2ec0,hkpweldingviewer_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00ddc830
pub fn hkstatisticsprocess_delete_from_offset_8(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00dd_c840,hkstatisticsprocess_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00cd28a0
pub fn object_delete_from_offset_88(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x58));
    typed_call!(FAMILY,0x00cd_2900,object_deleting_destructor_ov3(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00cd28b0
pub fn object_delete_from_offset_92(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x5c));
    typed_call!(FAMILY,0x00cd_2900,object_deleting_destructor_ov3(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00cd28c0
pub fn object_delete_from_offset_96(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x60));
    typed_call!(FAMILY,0x00cd_2900,object_deleting_destructor_ov3(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00cd28d0
pub fn object_delete_from_offset_100(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x64));
    typed_call!(FAMILY,0x00cd_2900,object_deleting_destructor_ov3(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00cd28e0
pub fn object_delete_from_offset_8(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00cd_2900,object_deleting_destructor_ov3(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00cd28f0
pub fn object_delete_from_offset_104(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x68));
    typed_call!(FAMILY,0x00cd_2900,object_deleting_destructor_ov3(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00cf5820
pub fn object_delete_from_offset_16_ov2(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x10));
    typed_call!(FAMILY,0x00cf_5890,object_deleting_destructor_ov4(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d0a1d0
pub fn object_delete_from_offset_4(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(0x00d0_a1a0, &args![this.addr().wrapping_sub(0x4), flags])
        .u32()
}

// Typed from 00d0a200
pub fn object_delete_from_offset_20(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x14));
    typed_call!(FAMILY,0x00d0_a240,object_deleting_destructor_ov8(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d0a210
pub fn object_delete_from_offset_24(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x18));
    typed_call!(FAMILY,0x00d0_a240,object_deleting_destructor_ov8(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d0a220
pub fn object_delete_from_offset_28(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x1c));
    typed_call!(FAMILY,0x00d0_a240,object_deleting_destructor_ov8(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d0a230
pub fn object_delete_from_offset_32(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00d0_a240,object_deleting_destructor_ov8(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d0ada0
pub fn object_delete_from_offset_20_ov2(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x14));
    typed_call!(FAMILY,0x00d0_adc0,object_deleting_destructor_ov9(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d0adb0
pub fn object_delete_from_offset_24_ov2(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x18));
    typed_call!(FAMILY,0x00d0_adc0,object_deleting_destructor_ov9(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d0b1c0
pub fn object_delete_from_offset_8_ov2(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(0x00d0_b1e0, &args![this.addr().wrapping_sub(0x8), flags])
        .u32()
}

// Typed from 00d0b1d0
pub fn object_delete_from_offset_12(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(0x00d0_b1e0, &args![this.addr().wrapping_sub(0xc), flags])
        .u32()
}

// Typed from 00d0bbc0
pub fn object_delete_from_offset_8_ov3(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d0_bbf0,object_deleting_destructor_ov10(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d0bbd0
pub fn object_delete_from_offset_12_ov2(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0xc));
    typed_call!(FAMILY,0x00d0_bbf0,object_deleting_destructor_ov10(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d0bbe0
pub fn object_delete_from_offset_16_ov3(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x10));
    typed_call!(FAMILY,0x00d0_bbf0,object_deleting_destructor_ov10(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d26870
pub fn object_delete_from_offset_16_ov4(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x10));
    typed_call!(FAMILY,0x00d2_6880,object_deleting_destructor_ov11(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d4bdf0
pub fn object_delete_from_offset_16_ov5(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x10));
    typed_call!(FAMILY,0x00d4_be00,object_deleting_destructor_ov12(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d57110
pub fn object_delete_from_offset_16_ov6(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x10));
    typed_call!(FAMILY,0x00d5_7120,object_deleting_destructor_ov14(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d5e840
pub fn object_delete_from_offset_20_ov3(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x14));
    typed_call!(FAMILY,0x00d5_e850,object_deleting_destructor_ov15(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d61220
pub fn object_delete_from_offset_12_ov3(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0xc));
    typed_call!(FAMILY,0x00d6_1260,object_deleting_destructor_ov16(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d61230
pub fn object_delete_from_offset_8_ov4(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d6_1260,object_deleting_destructor_ov16(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d63230
pub fn object_delete_from_offset_8_ov5(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d6_3250,object_deleting_destructor_ov17(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d63240
pub fn object_delete_from_offset_32_ov2(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00d6_3250,object_deleting_destructor_ov17(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d63430
pub fn object_delete_from_offset_32_ov3(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00d6_3450,object_deleting_destructor_ov18(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d63440
pub fn object_delete_from_offset_8_ov6(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d6_3450,object_deleting_destructor_ov18(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d63dd0
pub fn object_delete_from_offset_32_ov4(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00d6_3e10,object_deleting_destructor_ov19(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d63de0
pub fn object_delete_from_offset_8_ov7(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d6_3e10,object_deleting_destructor_ov19(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d63df0
pub fn object_delete_from_offset_40(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x28));
    typed_call!(FAMILY,0x00d6_3e10,object_deleting_destructor_ov19(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d63e00
pub fn object_delete_from_offset_44(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x2c));
    typed_call!(FAMILY,0x00d6_3e10,object_deleting_destructor_ov19(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d64980
pub fn object_delete_from_offset_8_ov8(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d6_49c0,object_deleting_destructor_ov20(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d64990
pub fn object_delete_from_offset_40_ov2(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x28));
    typed_call!(FAMILY,0x00d6_49c0,object_deleting_destructor_ov20(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d649a0
pub fn object_delete_from_offset_44_ov2(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x2c));
    typed_call!(FAMILY,0x00d6_49c0,object_deleting_destructor_ov20(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d649b0
pub fn object_delete_from_offset_32_ov5(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00d6_49c0,object_deleting_destructor_ov20(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d661e0
pub fn object_delete_from_offset_32_ov6(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00d6_6220,object_deleting_destructor_ov21(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d661f0
pub fn object_delete_from_offset_8_ov9(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d6_6220,object_deleting_destructor_ov21(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d66200
pub fn object_delete_from_offset_40_ov3(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x28));
    typed_call!(FAMILY,0x00d6_6220,object_deleting_destructor_ov21(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d66210
pub fn object_delete_from_offset_44_ov3(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x2c));
    typed_call!(FAMILY,0x00d6_6220,object_deleting_destructor_ov21(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d66b20
pub fn object_delete_from_offset_32_ov7(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00d6_6b60,object_deleting_destructor_ov22(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d66b30
pub fn object_delete_from_offset_8_ov10(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d6_6b60,object_deleting_destructor_ov22(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d66b40
pub fn object_delete_from_offset_40_ov4(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x28));
    typed_call!(FAMILY,0x00d6_6b60,object_deleting_destructor_ov22(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d66b50
pub fn object_delete_from_offset_44_ov4(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x2c));
    typed_call!(FAMILY,0x00d6_6b60,object_deleting_destructor_ov22(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d66ee0
pub fn object_delete_from_offset_32_ov8(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00d6_6f00,object_deleting_destructor_ov23(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d66ef0
pub fn object_delete_from_offset_8_ov11(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d6_6f00,object_deleting_destructor_ov23(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d678f0
pub fn object_delete_from_offset_44_ov5(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x2c));
    typed_call!(FAMILY,0x00d6_7930,object_deleting_destructor_ov24(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d67900
pub fn object_delete_from_offset_32_ov9(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00d6_7930,object_deleting_destructor_ov24(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d67910
pub fn object_delete_from_offset_8_ov12(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d6_7930,object_deleting_destructor_ov24(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d67920
pub fn object_delete_from_offset_40_ov5(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x28));
    typed_call!(FAMILY,0x00d6_7930,object_deleting_destructor_ov24(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d681e0
pub fn object_delete_from_offset_32_ov10(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00d6_8230,object_deleting_destructor_ov25(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d681f0
pub fn object_delete_from_offset_8_ov13(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d6_8230,object_deleting_destructor_ov25(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d68200
pub fn object_delete_from_offset_40_ov6(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x28));
    typed_call!(FAMILY,0x00d6_8230,object_deleting_destructor_ov25(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d68210
pub fn object_delete_from_offset_44_ov6(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x2c));
    typed_call!(FAMILY,0x00d6_8230,object_deleting_destructor_ov25(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d68220
pub fn object_delete_from_offset_48(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x30));
    typed_call!(FAMILY,0x00d6_8230,object_deleting_destructor_ov25(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d68730
pub fn object_delete_from_offset_40_ov7(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x28));
    typed_call!(FAMILY,0x00d6_8740,object_deleting_destructor_ov26(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d68830
pub fn object_delete_from_offset_8_ov14(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d6_8910,object_deleting_destructor_ov27(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d68900
pub fn object_delete_from_offset_32_ov11(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00d6_8910,object_deleting_destructor_ov27(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d69190
pub fn object_delete_from_offset_32_ov12(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00d6_91d0,object_deleting_destructor_ov28(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d691a0
pub fn object_delete_from_offset_8_ov15(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d6_91d0,object_deleting_destructor_ov28(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d691b0
pub fn object_delete_from_offset_40_ov8(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x28));
    typed_call!(FAMILY,0x00d6_91d0,object_deleting_destructor_ov28(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d691c0
pub fn object_delete_from_offset_44_ov7(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x2c));
    typed_call!(FAMILY,0x00d6_91d0,object_deleting_destructor_ov28(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d6a1b0
pub fn object_delete_from_offset_8_ov16(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d6_a1f0,object_deleting_destructor_ov29(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d6a1c0
pub fn object_delete_from_offset_40_ov9(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x28));
    typed_call!(FAMILY,0x00d6_a1f0,object_deleting_destructor_ov29(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d6a1d0
pub fn object_delete_from_offset_44_ov8(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x2c));
    typed_call!(FAMILY,0x00d6_a1f0,object_deleting_destructor_ov29(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d6a1e0
pub fn object_delete_from_offset_32_ov13(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00d6_a1f0,object_deleting_destructor_ov29(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d88030
pub fn object_delete_from_offset_64(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x40));
    typed_call!(FAMILY,0x00d8_8000,hkpconstraintcollisionfilter_deleting_destructor(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00d9ee10
pub fn object_delete_from_offset_8_ov17(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00d9_ee20,object_deleting_destructor_ov30(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00dcd470
pub fn object_delete_from_offset_16_ov7(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x10));
    typed_call!(FAMILY,0x00dc_d480,object_deleting_destructor_ov33(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00dda650
pub fn object_delete_from_offset_8_ov18(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00dd_a660,object_deleting_destructor_ov36(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00ddbec0
pub fn object_delete_from_offset_8_ov19(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00dd_bed0,object_deleting_destructor_ov38(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00ddcbf0
pub fn object_delete_from_offset_32_ov14(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00dd_cc10,object_deleting_destructor_ov39(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00ddcc00
pub fn object_delete_from_offset_8_ov20(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00dd_cc10,object_deleting_destructor_ov39(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00ddcd50
pub fn object_delete_from_offset_32_ov15(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x20));
    typed_call!(FAMILY,0x00dd_cd70,object_deleting_destructor_ov40(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00ddcd60
pub fn object_delete_from_offset_8_ov21(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00dd_cd70,object_deleting_destructor_ov40(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00de3040
pub fn object_delete_from_offset_40_ov10(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x28));
    typed_call!(FAMILY,0x00d6_8910,object_deleting_destructor_ov27(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00def4c0
pub fn object_delete_from_offset_8_ov22(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x8));
    typed_call!(FAMILY,0x00de_f500,object_deleting_destructor_ov41(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00def4d0
pub fn object_delete_from_offset_12_ov4(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0xc));
    typed_call!(FAMILY,0x00de_f500,object_deleting_destructor_ov41(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00def4e0
pub fn object_delete_from_offset_16_ov8(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x10));
    typed_call!(FAMILY,0x00de_f500,object_deleting_destructor_ov41(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00def4f0
pub fn object_delete_from_offset_20_ov4(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x14));
    typed_call!(FAMILY,0x00de_f500,object_deleting_destructor_ov41(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00df6db0
pub fn object_delete_from_offset_4_ov2(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(0x00df_6dd0, &args![this.addr().wrapping_sub(0x4), flags])
        .u32()
}

// Typed from 00df6dc0
pub fn object_delete_from_offset_8_ov23(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(0x00df_6dd0, &args![this.addr().wrapping_sub(0x8), flags])
        .u32()
}

// Typed from 00df7190
pub fn object_delete_from_offset_4_ov3(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(0x00df_71d0, &args![this.addr().wrapping_sub(0x4), flags])
        .u32()
}

// Typed from 00df71a0
pub fn object_delete_from_offset_8_ov24(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(0x00df_71d0, &args![this.addr().wrapping_sub(0x8), flags])
        .u32()
}

// Typed from 00df8930
pub fn object_delete_from_offset_12_ov5(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(0x00df_9470, &args![this.addr().wrapping_sub(0xc), flags])
        .u32()
}

// Typed from 00df8940
pub fn object_delete_from_offset_4_ov4(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(0x00df_9470, &args![this.addr().wrapping_sub(0x4), flags])
        .u32()
}

// Typed from 00df8950
pub fn object_delete_from_offset_8_ov25(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(0x00df_9470, &args![this.addr().wrapping_sub(0x8), flags])
        .u32()
}

// Typed from 00e3dc40
pub fn object_delete_from_offset_16_ov9(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let base = Ptr::new(this.addr().wrapping_sub(0x10));
    typed_call!(FAMILY,0x00e3_deb0,object_deleting_destructor_ov42(e,base,flags.to_le_bytes()[0]); words base, flags).addr()
}

// Typed from 00cc3a30
pub fn bhk_dashpot_action_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_sized(e, this, flags, 0x00cc_39b0, 0x00aa_1460, 0x10)
}

// Typed from 00ccc420
pub fn bhk_extended_mesh_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    destroy_sized(e, this, flags, 0x00cc_bc00, 0x00aa_1460, 0x18)
}

// Typed from 00cccfb0
pub fn bhk_extended_mesh_shape_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    destroy_sized(e, this, flags, 0x00cc_c720, 0x00aa_1460, 0x10)
}

// Typed from 00cc1f60
pub fn bhk_extra_data_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_sized(e, this, flags, 0x00cc_1e40, 0x00aa_1460, 0x24)
}

// Typed from 00cc7da0
pub fn bhk_generic_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    destroy_sized(e, this, flags, 0x00d5_0020, 0x00aa_1460, 0x10)
}

// Typed from 00cc7e50
pub fn bhk_fixed_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    destroy_sized(e, this, flags, 0x00cc_7d00, 0x00aa_1460, 0x10)
}

// Typed from 00cc8500
pub fn bhk_hinge_limits_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    destroy_sized(e, this, flags, 0x00cc_8480, 0x00aa_1460, 0x10)
}

// Typed from 00ca9920
pub fn bhk_malleable_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    destroy_sized(e, this, flags, 0x00ca_9860, 0x00aa_1460, 0x10)
}

// Typed from 00cc3300
pub fn bhk_motor_action_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_sized(e, this, flags, 0x00cc_3270, 0x00aa_1460, 0x10)
}

// Typed from 00cb8480
pub fn bhk_orient_hinged_body_action_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    destroy_sized(e, this, flags, 0x00cb_83f0, 0x00aa_1460, 0x10)
}

// Typed from 00ca5340
pub fn bhk_packed_ni_tri_strips_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    destroy_sized(e, this, flags, 0x00ca_5290, 0x00aa_1460, 0x14)
}

// Typed from 00ccb160
pub fn bhk_height_field_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    destroy_sized(e, this, flags, 0x00d5_4e60, 0x00aa_1460, 0x14)
}

// Typed from 00c7a8b0
pub fn bhk_ragdoll_share_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    destroy_sized(e, this, flags, 0x00c7_6240, 0x00aa_1460, 0x20)
}

// Typed from 00cb9b60
pub fn bhk_ball_and_socket_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    destroy_sized(e, this, flags, 0x00cc_9640, 0x00aa_1460, 0x10)
}

// Typed from 00cb9c10
pub fn bhk_ragdoll_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    destroy_sized(e, this, flags, 0x00cc_66b0, 0x00aa_1460, 0x10)
}

// Typed from 00cba6d0
pub fn bhk_ragdoll_template_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    destroy_sized(e, this, flags, 0x00cb_a1d0, 0x00aa_1460, 0x40)
}

// Typed from 00cbb130
pub fn bhk_ragdoll_template_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    destroy_sized(e, this, flags, 0x00cb_af90, 0x00aa_1460, 0x1c)
}

// Typed from 00cc74e0
pub fn bhk_prismatic_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    destroy_sized(e, this, flags, 0x00cc_7450, 0x00aa_1460, 0x10)
}

// Typed from 00cc5f10
pub fn bhk_ragdoll_limits_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    destroy_sized(e, this, flags, 0x00cc_5e60, 0x00aa_1460, 0x10)
}

// Typed from 00c87dc0
pub fn bhk_ref_object_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_sized(e, this, flags, 0x00c8_7d20, 0x00aa_1460, 0xc)
}

// Typed from 00c8a7e0
pub fn bhk_binary_action_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_sized(e, this, flags, 0x00c8_a720, 0x00aa_1460, 0x10)
}

// Typed from 00cc2b40
pub fn bhk_spring_action_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_sized(e, this, flags, 0x00cc_2ac0, 0x00aa_1460, 0x10)
}

// Typed from 00ca3980
pub fn hk_packed_ni_tri_strips_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    destroy_sized(e, this, flags, 0x00ca_3570, 0x00aa_1460, 0x30)
}

// Typed from 00c88410
pub fn bhk_limited_hinge_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    destroy_sized(e, this, flags, 0x00ca_a140, 0x00aa_1460, 0x10)
}

// Typed from 00c88a20
pub fn weapon_object_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_sized(e, this, flags, 0x00c8_8930, 0x00aa_1460, 0x2c)
}

// Typed from 00d6ad00
pub fn hkpbroadphaseviewer_create_viewer(e: &mut Engine, process_contexts: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x38]).u32();
    e.mem.set_u16(block + 4, 0x38);
    let object = e.call(0x00d6_a940, &args![block, process_contexts]).u32();
    if object != 0 {
        object.wrapping_add(8)
    } else {
        0
    }
}

// Typed from 00d699c0
pub fn hkpconstraintviewer_create_viewer(e: &mut Engine, process_contexts: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x38]).u32();
    e.mem.set_u16(block + 4, 0x38);
    let object = e.call(0x00d6_98b0, &args![block, process_contexts]).u32();
    if object != 0 {
        object.wrapping_add(8)
    } else {
        0
    }
}

// Typed from 00d68e00
pub fn hkpconvexradiusviewer_create_viewer(e: &mut Engine, process_contexts: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x44]).u32();
    e.mem.set_u16(block + 4, 0x44);
    let object = e.call(0x00d6_8b90, &args![block, process_contexts]).u32();
    if object != 0 {
        object.wrapping_add(8)
    } else {
        0
    }
}

// Typed from 00d6a810
pub fn hkpmidphaseviewer_create_viewer(e: &mut Engine, process_contexts: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x38]).u32();
    e.mem.set_u16(block + 4, 0x38);
    let object = e.call(0x00d6_a280, &args![block, process_contexts]).u32();
    if object != 0 {
        object.wrapping_add(8)
    } else {
        0
    }
}

// Typed from 00d66c50
pub fn hkpmousepickingviewer_create_viewer(e: &mut Engine, process_contexts: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x34]).u32();
    e.mem.set_u16(block + 4, 0x34);
    let object = e.call(0x00d6_6b90, &args![block, process_contexts]).u32();
    if object != 0 {
        object.wrapping_add(8)
    } else {
        0
    }
}

// Typed from 00d66770
pub fn hkpphantomdisplayviewer_create_viewer(e: &mut Engine, process_contexts: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x3c]).u32();
    e.mem.set_u16(block + 4, 0x3c);
    let object = e.call(0x00d6_6430, &args![block, process_contexts]).u32();
    if object != 0 {
        object.wrapping_add(8)
    } else {
        0
    }
}

// Typed from 00d65910
pub fn hkpshapedisplayviewer_create_viewer(e: &mut Engine, process_contexts: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x74]).u32();
    e.mem.set_u16(block + 4, 0x74);
    let object = e.call(0x00d6_57d0, &args![block, process_contexts]).u32();
    if object != 0 {
        object.wrapping_add(8)
    } else {
        0
    }
}

// Typed from 00d65180
pub fn hkpsimulationislandviewer_create_viewer(e: &mut Engine, process_contexts: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x48]).u32();
    e.mem.set_u16(block + 4, 0x48);
    let object = e.call(0x00d6_4a50, &args![block, process_contexts]).u32();
    if object != 0 {
        object.wrapping_add(8)
    } else {
        0
    }
}

// Typed from 00d645f0
pub fn hkpswepttransformdisplayviewer_create_viewer(e: &mut Engine, process_contexts: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x3c]).u32();
    e.mem.set_u16(block + 4, 0x3c);
    let object = e.call(0x00d6_4260, &args![block, process_contexts]).u32();
    if object != 0 {
        object.wrapping_add(8)
    } else {
        0
    }
}

// Typed from 00d686b0
pub fn hkptoicontactpointviewer_create_viewer(e: &mut Engine, process_contexts: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x2c]).u32();
    e.mem.set_u16(block + 4, 0x2c);
    let object = e.call(0x00d6_82d0, &args![block, process_contexts]).u32();
    if object != 0 {
        object.wrapping_add(8)
    } else {
        0
    }
}

// Typed from 00d67d60
pub fn hkptoicountviewer_create_viewer(e: &mut Engine, process_contexts: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x40]).u32();
    e.mem.set_u16(block + 4, 0x40);
    let object = e.call(0x00d6_7ce0, &args![block, process_contexts]).u32();
    if object != 0 {
        object.wrapping_add(8)
    } else {
        0
    }
}

// Typed from 00d63d60
pub fn hkpvehicleviewer_create_viewer(e: &mut Engine, process_contexts: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x3c]).u32();
    e.mem.set_u16(block + 4, 0x3c);
    let object = e.call(0x00d6_3c50, &args![block, process_contexts]).u32();
    if object != 0 {
        object.wrapping_add(8)
    } else {
        0
    }
}

// Typed from 00ddc160
pub fn hkstatisticsprocess_create_viewer(e: &mut Engine, process_contexts: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x44]).u32();
    e.mem.set_u16(block + 4, 0x44);
    let object = e.call(0x00dd_bf00, &args![block, process_contexts]).u32();
    if object != 0 {
        object.wrapping_add(8)
    } else {
        0
    }
}

// Typed from 00d62e20
pub fn object_create_viewer(e: &mut Engine, process_contexts: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x2c]).u32();
    e.mem.set_u16(block + 4, 0x2c);
    let object = e.call(0x00d6_26b0, &args![block, process_contexts]).u32();
    if object != 0 {
        object.wrapping_add(8)
    } else {
        0
    }
}

// Typed from 00d687c0
pub fn object_create_viewer_ov2(e: &mut Engine, process_contexts: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x34]).u32();
    e.mem.set_u16(block + 4, 0x34);
    let object = e.call(0x00d6_8770, &args![block, process_contexts]).u32();
    if object != 0 {
        object.wrapping_add(8)
    } else {
        0
    }
}

// Typed from 00d68890
pub fn object_create_viewer_ov3(e: &mut Engine, process_contexts: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x34]).u32();
    e.mem.set_u16(block + 4, 0x34);
    let object = e.call(0x00d6_8840, &args![block, process_contexts]).u32();
    if object != 0 {
        object.wrapping_add(8)
    } else {
        0
    }
}
