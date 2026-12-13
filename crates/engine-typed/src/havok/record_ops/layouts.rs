//! Havok record layouts shared by the operations and their differential fixtures.
use engine_core::prelude::*;
use engine_core::types::BSSimpleList;
crate::image! {
    pub struct ArrayOfTuplesImplementation / ArrayOfTuplesImplementationImage: 0x28 {
        0x0 reserved_0: [u8; 12],
        0x0c view: Inline<ArrayOfTuplesView> = [u8; 20],
        0x20 elements: Ptr = u32,
        0x24 tuple_size: i32,
    }
}

crate::image! {
    pub struct ArrayOfTuplesView / ArrayOfTuplesViewImage: 0x14 {
        0x0 reserved_0: [u8; 12],
        0x0c tuples: Ptr<ArrayOfTuplesImplementation> = u32,
        0x10 first_index: i32,
    }
}

crate::image! {
    pub struct BhkLiquidAction / BhkLiquidActionImage: 0x40 {
        0x0 reserved_0: [u8; 8],
        0x08 phkObject: u32,
        0x0C pInfo: u32,
        0x10 pTargetObject: u32,
        0x14 fNeighborDistance: f32,
        0x18 fNeighborStrength: f32,
        0x1C fInitialStickForce: f32,
        0x20 fStickStrength: f32,
        0x24 StickPoint: u32,
        0x28 reserved_28: [u8; 8],
        0x30 StickNormal: u32,
        0x34 reserved_34: [u8; 8],
        0x3C bFirstUpdate: u8,
        0x3d reserved_3d: [u8; 3],
    }
}

crate::image! {
    pub struct BhkNiCollisionObject / BhkNiCollisionObjectImage: 0x14 {
        0x0 reserved_0: [u8; 8],
        0x08 m_pkSceneObject: Ptr = u32,
        0x0c m_uFlags: u16,
        0xe reserved_e: [u8; 2],
        0x10 spWorldObject: Ptr = u32,
    }
}

crate::image! {
    pub struct BhkNiTriStripsShape / BhkNiTriStripsShapeImage: 0x14 {
        0x0 reserved_0: [u8; 8],
        0x08 phkObject: Ptr = u32,
        0x0c pInfo: Ptr = u32,
        0x10 eMaterial: u32,
    }
}

crate::image! {
    pub struct BhkOrientHingedBodyAction / BhkOrientHingedBodyActionImage: 0x10 {
        0x0 reserved_0: [u8; 8],
        0x08 phkObject: Ptr = u32,
        0x0c pInfo: Ptr = u32,
    }
}

crate::image! {
    pub struct BhkPackedNiTriStripsShape / BhkPackedNiTriStripsShapeImage: 0x14 {
        0x0 reserved_0: [u8; 8],
        0x08 phkObject: Ptr = u32,
        0x0c pInfo: Ptr = u32,
        0x10 eMaterial: u32,
    }
}

crate::image! {
    pub struct BhkPickData / BhkPickDataImage: 0xb0 {
        0x0 reserved_0: [u8; 128],
        0x80 rootCollidable: Ptr = u32,
        0x84 reserved_84: [u8; 44],
    }
}

crate::image! {
    pub struct BhkPrismaticConstraint / BhkPrismaticConstraintImage: 0x10 {
        0x0 reserved_0: [u8; 8],
        0x08 phkObject: Ptr = u32,
        0x0c pInfo: Ptr = u32,
    }
}

crate::image! {
    pub struct BhkRagdollPenetrationUtil / BhkRagdollPenetrationUtilImage: 0x30 {
        0x00 vtable: u32,
        0x04 activeSystemsVtable: u32,
        0x08 pActiveSystems: Ptr = u32,
        0x0c iActiveSystemsSize: u32,
        0x10 iActiveSystemsReserved: u32,
        0x14 iGroup: i32,
        0x18 bAttemptToInitializeNextUpdate: bool,
        0x19 reserved_19: [u8; 3],
        0x1c uiInitAttempts: u32,
        0x20 timerStart: u64 = [u8; 8],
        0x28 timerLimit: u64 = [u8; 8],
    }
}

crate::image! {
    pub struct BhkRigidBody / BhkRigidBodyImage: 0x1c {
        0x0 reserved_0: [u8; 8],
        0x08 phkObject: Ptr = u32,
        0x0c pInfo: Ptr = u32,
        0x10 iFlags: u32,
        0x14 ActionConstraint: Inline<BSSimpleList> = [u8; 8],
    }
}

crate::image! {
    pub struct BhkWorld / BhkWorldImage: 0xa0 {
        0x0 reserved_0: [u8; 12],
        0x0c pInfo: Ptr = u32,
        0x10 pDebugger: Ptr = u32,
        0x14 bAdded: bool,
        0x15 bEnabled: bool,
        0x16 bDebugDisplay: bool,
        0x17 reserved_17: [u8; 1],
        0x18 iBatchAdd: u32,
        0x1c iBatchRemove: u32,
        0x20 reserved_20: [u8; 12],
        0x2c pEntityBatch: Ptr = u32,
        0x30 iEntityBatchCount: u32,
        0x34 pPhantomBatch: Ptr = u32,
        0x38 iPhantomBatchCount: u32,
        0x3c pActionBatch: Ptr = u32,
        0x40 iActionBatchCount: u32,
        0x44 pConstraintInstanceBatch: Ptr = u32,
        0x48 iConstraintInstanceBatchCount: u32,
        0x4c pEntityRemoveBatch: Ptr = u32,
        0x50 iEntityRemoveBatchCount: u32,
        0x54 reserved_54: [u8; 12],
        0x60 origin: [f32; 4],
        0x70 entityListeners: Ptr = u32,
        0x74 entityListenerCount: i32,
        0x78 reserved_78: [u8; 4],
        0x7c debugColorData: Ptr = u32,
        0x80 debugColorCount: u32,
        0x84 reserved_84: [u8; 4],
        0x88 fOriginalTau: f32,
        0x8c fOriginalDamping: f32,
        0x90 reserved_90: [u8; 16],
    }
}

crate::image! {
    pub struct ClassMap / ClassMapImage: 0x10 {
        0x0 reserved_0: [u8; 16],
    }
}

crate::image! {
    pub struct ConvexListShape / ConvexListShapeImage: 0x50 {
        0x00 vtable: u32,
        0x4 reserved_4: [u8; 12],
        0x10 radius: f32,
        0x14 reserved_14: [u8; 44],
        0x40 use_stored_bounds: u8,
        0x41 reserved_41: [u8; 3],
        0x44 children: u32,
        0x48 child_count: i32,
        0x4c reserved_4c: [u8; 4],
    }
}

crate::image! {
    pub struct HkArrayBase / HkArrayBaseImage: 0xC {
        0x00 m_data: Ptr = u32,
        0x04 m_size: i32,
        0x08 m_capacityAndFlags: u32,
    }
}

crate::image! {
    pub struct HkCachedHashMap / HkCachedHashMapImage: 0x10 {
        0x00 m_elem: u32,
        0x04 m_numElems: i32,
        0x08 m_hashMod: i32,
        0xc reserved_c: [u8; 4],
    }
}

crate::image! {
    pub struct HkDataArrayNative / HkDataArrayNativeImage: 0x2c {
        0x0 reserved_0: [u8; 4],
        0x04 memory_size: u16,
        0x06 external_count: u16,
        0x08 reference_count: u32,
        0x0c world: Ptr<HkDataWorldNative> = u32,
        0x10 data: Ptr = u32,
        0x14 count: u32,
        0x18 stride: u32,
        0x1c member_type: u32,
        0x20 class: Ptr = u32,
        0x24 element_type: u32,
        0x28 tuple_size: u32,
    }
}

crate::image! {
    pub struct HkDataClassDict / HkDataClassDictImage: 0x40 {
        0x0 reserved_0: [u8; 8],
        0x08 reference_count: i32,
        0x0c world: Ptr<HkDataWorldDict> = u32,
        0x10 reserved_10: [u8; 4],
        0x14 version: i32,
        0x18 parent: Ptr<HkDataClassDict> = u32,
        0x1c reserved_1c: [u8; 12],
        0x28 members: Ptr = u32,
        0x2c member_count: i32,
        0x30 reserved_30: [u8; 16],
    }
}

crate::image! {
    pub struct HkDataObjectNative / HkDataObjectNativeImage: 0x18 {
        0x0 reserved_0: [u8; 4],
        0x04 memory_size: u16,
        0x06 external_count: u16,
        0x08 reference_count: u32,
        0x0c object: Ptr = u32,
        0x10 class: Ptr = u32,
        0x14 world: Ptr<HkDataWorldNative> = u32,
    }
}

crate::image! {
    pub struct HkDataWorldDict / HkDataWorldDictImage: 0x0c {
        0x0 reserved_0: [u8; 6],
        0x06 kind: u16,
        0x08 tracker: Ptr<ObjectTracker> = u32,
    }
}

crate::image! {
    pub struct HkDataWorldNative / HkDataWorldNativeImage: 0x28 {
        0x0 reserved_0: [u8; 4],
        0x04 memory_size: u16,
        0x06 reference_count: u16,
        0x08 class_registry: Ptr = u32,
        0x0c instance_registry: Ptr = u32,
        0x10 classes: Inline<ClassMap> = [u8; 16],
        0x20 contents: Ptr = u32,
        0x24 contents_class: Ptr = u32,
    }
}

crate::image! {
    pub struct HkDebugDisplay / HkDebugDisplayImage: 0x18 {
        0x0 reserved_0: [u8; 8],
        0x08 handlers: Ptr = u32,
        0x0c handlerCount: i32,
        0x10 handlerCapacity: u32,
        0x14 lock: Ptr = u32,
    }
}

crate::image! {
    pub struct HkIArchive / HkIArchiveImage: 0x10 {
        0x0 reserved_0: [u8; 8],
        0x08 reader: Ptr = u32,
        0x0c swapBytes: bool,
        0xd reserved_d: [u8; 3],
    }
}

crate::image! {
    pub struct HkMapBase / HkMapBaseImage: 0xC {
        0x00 m_elem: u32,
        0x04 m_numElems: u32,
        0x08 m_hashMod: i32,
    }
}

crate::image! {
    pub struct HkMemorySystemFrameInfo / HkMemorySystemFrameInfoImage: 0x8 {
        0x00 m_stackSize: i32,
        0x04 m_solverBufferSize: i32,
    }
}

crate::image! {
    pub struct HkPackedNiTriStripsData / HkPackedNiTriStripsDataImage: 0x30 {
        0x0 reserved_0: [u8; 8],
        0x08 uiKeyCount: u32,
        0x0c uiVertCount: u32,
        0x10 usPartCount: u16,
        0x12 reserved_12: [u8; 2],
        0x14 paTriData: u32,
        0x18 paVertData: u32,
        0x1c reserved_1c: [u8; 8],
        0x24 paSubPartData: u32,
        0x28 reserved_28: [u8; 8],
    }
}

crate::image! {
    pub struct HkPackedNiTriStripsShape / HkPackedNiTriStripsShapeImage: 0xb0 {
        0x0 reserved_0: [u8; 20],
        0x14 m_disableWelding: u8,
        0x15 reserved_15: [u8; 107],
        0x80 fAabbScale: f32,
        0x84 spTriStripsData: Ptr<HkPackedNiTriStripsData> = u32,
        0x88 reserved_88: [u8; 24],
        0xa0 fRadius: f32,
        0xa4 reserved_a4: [u8; 12],
    }
}

crate::image! {
    pub struct HkStdioStreamWriter / HkStdioStreamWriterImage: 0x10 {
        0x0 reserved_0: [u8; 4],
        0x04 m_memSizeAndFlags: u16,
        0x06 m_referenceCount: i16,
        0x08 file: Ptr = u32,
        0x0C closes_file: bool,
        0xd reserved_d: [u8; 3],
    }
}

crate::image! {
    pub struct HkStringBuf / HkStringBufImage: 0x8c {
        0x00 m_data: Ptr = u32,
        0x04 m_size: i32,
        0x08 m_capacityAndFlags: u32,
        0xc reserved_c: [u8; 128],
    }
}

crate::image! {
    pub struct HkStringPtr / HkStringPtrImage: 0x4 {
        0x00 m_stringAndFlag: u32,
    }
}

crate::image! {
    pub struct HkStructureLayout / HkStructureLayoutImage: 0x4 {
        0x00 m_rules: u32,
    }
}

crate::image! {
    pub struct HkSystemMemoryBlockServer / HkSystemMemoryBlockServerImage: 0x14 {
        0x0 reserved_0: [u8; 4],
        0x04 m_recommendedSize: u32,
        0x08 m_memoryUsed: u32,
        0x0C m_memoryLimit: u32,
        0x10 m_allocator: u32,
    }
}

crate::image! {
    pub struct HkgpConvexHull / HkgpConvexHullImage: 0x14 {
        0x0 reserved_0: [u8; 4],
        0x04 memory_size: u16,
        0x06 reference_count: u16,
        0x08 implementation: Ptr<HkgpConvexHullImpl> = u32,
        0x0c extra_word: u32,
        0x10 owned_object: Ptr = u32,
    }
}

crate::image! {
    pub struct HkgpConvexHullImpl / HkgpConvexHullImplImage: 0x1c0 {
        0x0 reserved_0: [u8; 4],
        0x04 index_argument: f32,
        0x8 reserved_8: [u8; 28],
        0x24 vertex_list: Ptr = u32,
        0x28 vertex_count: i32,
        0x2c reserved_2c: [u8; 40],
        0x54 planes: Ptr = u32,
        0x58 plane_count: i32,
        0x5c reserved_5c: [u8; 332],
        0x1a8 dimensions: i32,
        0x1ac reserved_1ac: [u8; 4],
        0x1b0 report_value: u32,
        0x1b4 mass_properties_valid: bool,
        0x1b5 indices_valid: bool,
        0x1b6 reserved_1b6: [u8; 10],
    }
}

crate::image! {
    pub struct HkpBoxShape / HkpBoxShapeImage: 0x30 {
        0x00 vtable: u32,
        0x04 m_memSizeAndFlags: u16,
        0x06 m_referenceCount: i16,
        0x08 m_userData: u32,
        0x0C m_type: u32,
        0x10 m_radius: f32,
        0x14 reserved_14: [u8; 28],
    }
}

crate::image! {
    pub struct HkpCharacterMotion / HkpCharacterMotionImage: 0x120 {
        0x00 vtable: u32,
        0x4 reserved_4: [u8; 284],
    }
}

crate::image! {
    pub struct HkpCollisionDispatcher / HkpCollisionDispatcherImage: 0x1e50 {
        0x00 vtable: u32,
        0x04 m_memSizeAndFlags: u16,
        0x06 m_referenceCount: i16,
        0x08 m_defaultCollisionAgent: u32,
        0xc reserved_c: [u8; 388],
        0x190 m_numAgent2Types: i32,
        0x194 reserved_194: [u8; 3340],
        0xEA0 m_numAgent3Types: i32,
        0xea4 reserved_ea4: [u8; 3964],
        0x1E20 m_collisionAgentRegistered: bool,
        0x1E21 m_agent3Registered: bool,
        0x1E22 m_midphaseAgent3Registered: bool,
        0x1E23 m_checkEnabled: bool,
        0x1E24 m_shapeInheritanceData: u32,
        0x1E28 m_shapeInheritanceSize: i32,
        0x1E2C m_shapeInheritanceCapacityAndFlags: u32,
        0x1E30 m_debugAgent2Table: u32,
        0x1E34 m_debugAgent2TablePred: u32,
        0x1E38 m_debugAgent3Table: u32,
        0x1E3C m_debugAgent3TablePred: u32,
        0x1E40 m_expectedMaxLinearVelocity: f32,
        0x1E44 m_expectedMinPsiDeltaTime: f32,
        0x1e48 reserved_1e48: [u8; 8],
    }
}

crate::image! {
    pub struct HkpContinuousSimulation / HkpContinuousSimulationImage: 0x50 {
        0x00 vtable: u32,
        0x4 reserved_4: [u8; 8],
        0x0c world: Ptr = u32,
        0x10 byte_10: u8,
        0x11 reserved_11: [u8; 3],
        0x14 float_14: f32,
        0x18 float_18: f32,
        0x1c float_1c: f32,
        0x20 float_20: f32,
        0x24 reserved_24: [u8; 4],
        0x28 word_28: u32,
        0x2c reserved_2c: [u8; 4],
        0x30 event_data: u32,
        0x34 event_count: i32,
        0x38 event_capacity: u32,
        0x3c reserved_3c: [u8; 12],
        0x48 toi_resource_manager: Ptr = u32,
        0x4c processed_toi_count: i32,
    }
}

crate::image! {
    pub struct HkpConvexTransformShape / HkpConvexTransformShapeImage: 0x60 {
        0x00 vtable: u32,
        0x4 reserved_4: [u8; 20],
        0x18 m_childShape: u32,
        0x1c reserved_1c: [u8; 68],
    }
}

crate::image! {
    pub struct HkpConvexTranslateShape / HkpConvexTranslateShapeImage: 0x30 {
        0x00 vtable: u32,
        0x4 reserved_4: [u8; 20],
        0x18 m_childShape: u32,
        0x1c reserved_1c: [u8; 20],
    }
}

crate::image! {
    pub struct HkpExtendedMeshShape / HkpExtendedMeshShapeImage: 0x100 {
        0x0 reserved_0: [u8; 176],
        0xb0 m_numBitsForSubpartIndex: u32,
        0xb4 m_trianglesSubpartsData: u32,
        0xb8 m_trianglesSubpartsSize: u32,
        0xbc reserved_bc: [u8; 4],
        0xc0 m_shapesSubpartsData: u32,
        0xc4 m_shapesSubpartsSize: u32,
        0xc8 reserved_c8: [u8; 4],
        0xcc m_weldingInfoData: u32,
        0xd0 m_weldingInfoSize: u32,
        0xd4 reserved_d4: [u8; 4],
        0xd8 m_weldingType: u8,
        0xd9 reserved_d9: [u8; 3],
        0xdc m_defaultCollisionFilterInfo: u32,
        0xe0 reserved_e0: [u8; 4],
        0xe4 m_radius: u32,
        0xe8 reserved_e8: [u8; 24],
    }
}

crate::image! {
    pub struct HkpLinearParametricCurve / HkpLinearParametricCurveImage: 0x40 {
        0x0 reserved_0: [u8; 8],
        0x08 m_smoothingFactor: f32,
        0x0C m_closedLoop: u8,
        0xd reserved_d: [u8; 3],
        0x10 m_dirNotParallelToTangentAlongWholePath: Inline<[f32; 4]> = [u8; 16],
        0x20 m_points: Inline<HkArrayBase> = [u8; 12],
        0x2C m_distance: Inline<HkArrayBase> = [u8; 12],
        0x38 reserved_38: [u8; 8],
    }
}

crate::image! {
    pub struct HkpLinkedCollidable / HkpLinkedCollidableImage: 0x60 {
        0x0 reserved_0: [u8; 16],
        0x10 m_ownerOffset: i8,
        0x11 reserved_11: [u8; 63],
        0x50 m_collisionEntries: Inline<HkArrayBase> = [u8; 12],
        0x5c reserved_5c: [u8; 4],
    }
}

crate::image! {
    pub struct HkpListShape / HkpListShapeImage: 0x70 {
        0x0 reserved_0: [u8; 24],
        0x18 m_childInfo: Ptr = u32,
        0x1c m_childInfoSize: i32,
        0x20 m_childInfoCapacityAndFlags: u32,
        0x24 reserved_24: [u8; 12],
        0x30 m_aabbHalfExtents: Inline<[f32; 4]> = [u8; 16],
        0x40 m_aabbCenter: Inline<[f32; 4]> = [u8; 16],
        0x50 reserved_50: [u8; 32],
    }
}

crate::image! {
    pub struct HkpMultiSphereShape / HkpMultiSphereShapeImage: 0xa0 {
        0x00 vtable: u32,
        0x04 m_memSizeAndFlags: u16,
        0x06 m_referenceCount: i16,
        0x08 m_userData: u32,
        0x0C m_type: u32,
        0x10 m_numSpheres: i32,
        0x14 reserved_14: [u8; 140],
    }
}

crate::image! {
    pub struct HkpSimulationIsland / HkpSimulationIslandImage: 0x6c {
        0x00 vtable: u32,
        0x04 m_memSizeAndFlags: u16,
        0x06 m_referenceCount: i16,
        0x08 m_maxSizeOfSchema: i32,
        0x0C m_sizeOfSchemas: i32,
        0x10 m_numSolverResults: i32,
        0x14 m_numSolverElemTemps: i32,
        0x18 m_world: Ptr = u32,
        0x1C m_numConstraints: i32,
        0x20 m_storageIndex: u16,
        0x22 m_dirtyListIndex: u16,
        0x24 m_splitCheckFrameCounter: u8,
        0x25 flags: u8,
        0x26 flags2: u8,
        0x27 reserved_27: [u8; 1],
        0x28 m_threadId: u32,
        0x2C m_markCount: u16,
        0x2e reserved_2e: [u8; 2],
        0x30 m_timeSinceLastHighFrequencyCheck: f32,
        0x34 m_timeSinceLastLowFrequencyCheck: f32,
        0x38 m_actions: Ptr = u32,
        0x3C m_actionsSize: i32,
        0x40 m_actionsCapacity: u32,
        0x44 m_timeOfDeactivation: f32,
        0x48 m_entities: Ptr = u32,
        0x4C m_entitiesSize: i32,
        0x50 m_entitiesCapacity: u32,
        0x54 reserved_54: [u8; 4],
        0x58 m_bytesUsedInLastSector: u32,
        0x5C m_sectors: Ptr = u32,
        0x60 m_sectorsSize: i32,
        0x64 m_sectorsCapacity: u32,
        0x68 reserved_68: [u8; 4],
    }
}

crate::image! {
    pub struct HkpSphereShape / HkpSphereShapeImage: 0x20 {
        0x00 vtable: u32,
        0x4 reserved_4: [u8; 12],
        0x10 m_radius: f32,
        0x14 reserved_14: [u8; 12],
    }
}

crate::image! {
    pub struct HkpTransformShape / HkpTransformShapeImage: 0x70 {
        0x0 reserved_0: [u8; 20],
        0x14 m_childShape: Ptr = u32,
        0x18 reserved_18: [u8; 88],
    }
}

crate::image! {
    pub struct HkpTriangleShape / HkpTriangleShapeImage: 0x60 {
        0x00 vtable: u32,
        0x4 reserved_4: [u8; 12],
        0x10 m_radius: f32,
        0x14 m_weldingInfo: u16,
        0x16 m_weldingType: u8,
        0x17 m_isExtruded: u8,
        0x18 reserved_18: [u8; 72],
    }
}

crate::image! {
    pub struct ObjectTracker / ObjectTrackerImage: 0x88 {
        0x0 reserved_0: [u8; 44],
        0x2c contents: Ptr = u32,
        0x30 reserved_30: [u8; 88],
    }
}

crate::image! {
    pub struct PrismaticCinfo / PrismaticCinfoImage: 0x14 {
        0x0 reserved_0: [u8; 4],
        0x04 data: Ptr = u32,
        0x8 reserved_8: [u8; 12],
    }
}

crate::image! {
    pub struct TriStripsShape / TriStripsShapeImage: 0x90 {
        0x0 reserved_0: [u8; 112],
        0x70 m_scale_x: f32,
        0x74 m_scale_y: f32,
        0x78 m_scale_z: f32,
        0x7c m_scale_w: f32,
        0x80 m_radius: f32,
        0x84 reserved_84: [u8; 4],
        0x88 m_entries: Ptr = u32,
        0x8c reserved_8c: [u8; 4],
    }
}
