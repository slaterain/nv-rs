//! The classes of the geometry family, once each, at their PC offsets. Names marked (Xbox PDB) are the
//! prototype's (the PC's offsets of `NiGeometryData` match all 19 of its fields); the others say what
//! the code does with the field. A class read only as far as these functions read it says so; its size
//! is then where the last field read ends.

use crate::image;

image! {
    /// `NiGeometryData` (Xbox PDB), the object that owns a geometry's arrays.
    pub struct GeometryData / GeometryDataImage: 0x40 {
        0x00 vtable: u32,
        /// `m_uiRefCount` (Xbox PDB, of `NiRefObject`).
        0x04 m_uiRefCount: u32,
        /// `m_usVertices` (Xbox PDB): the vertex count every array is sized by.
        0x08 m_usVertices: u16,
        0x0a unknown_0a: u16,
        /// `m_usDataFlags` (Xbox PDB): bit 0 the texture set count, the bits 0xf000 the binormals and
        /// tangents stored after the normals (the normal array is then three normals long).
        0x0c m_usDataFlags: u16,
        /// `m_usDirtyFlags` (Xbox PDB): the low 12 bits the parts to pack again, the bits 0x7000 the
        /// consistency (0x4000 static).
        0x0e m_usDirtyFlags: u16,
        /// `m_kBound` (Xbox PDB): the centre and the radius.
        0x10 m_kBound: [u32; 4],
        /// `m_pkVertex` (Xbox PDB): 12 bytes a vertex.
        0x20 m_pkVertex: u32,
        /// `m_pkNormal` (Xbox PDB): 12 bytes a vertex, then the binormals and the tangents when the
        /// data flags say so.
        0x24 m_pkNormal: u32,
        /// `m_pkColor` (Xbox PDB): four floats a vertex.
        0x28 m_pkColor: u32,
        /// `m_pkTexture` (Xbox PDB): two floats a vertex for each texture set.
        0x2c m_pkTexture: u32,
        /// `m_spAdditionalGeomData` (Xbox PDB).
        0x30 m_spAdditionalGeomData: u32,
        /// `m_pkBuffData` (Xbox PDB): the renderer's buffer data.
        0x34 m_pkBuffData: u32,
        /// `m_ucKeepFlags` (Xbox PDB): which arrays outlive the renderer's packing (1 vertices,
        /// 2 normals, 4 colours, 8 texture coordinates, 0x10 the triangles).
        0x38 m_ucKeepFlags: u8,
        /// `m_ucCompressFlags` (Xbox PDB).
        0x39 m_ucCompressFlags: u8,
        /// `m_bVBLocked` and `m_bVBLockWrite` (Xbox PDB).
        0x3a m_bVBLocked: u8,
        0x3b m_bVBLockWrite: u8,
        /// `m_bSaveVertexData` (Xbox PDB).
        0x3c m_bSaveVertexData: u8,
        0x3d padding_3d: [u8; 3],
    }

    /// The packer entry a converter takes (`NiPackerEntry`, the Xbox PDB's name of the type the
    /// element pack builds on its stack), 0x30 bytes.
    pub struct PackerEntry / PackerEntryImage: 0x30 {
        /// The destination type (0 to 3: one to four floats; 4 a colour word; 5 four bytes; 6 and 7
        /// two and four 16-bit integers).
        0x00 uiType: u32,
        /// The source format (1 to 4: one to four floats; the higher ones integers of other widths).
        0x04 uiFormat: u32,
        /// The vertex count, read again after each vertex.
        0x08 usCount: u16,
        /// The upper half of the count's word: the element pack leaves whatever its stack held.
        0x0a usCountHigh: u16,
        /// The 16-bit index array a skin partition maps its vertices through, or 0.
        0x0c pusIndex: u32,
        /// The source array, or 0.
        0x10 pSource: u32,
        /// The bytes of a source element the plain copies take.
        0x14 uiElementSize: u32,
        /// The bytes from one source element to the next.
        0x18 uiSourceStride: u32,
        /// The bytes the destination type writes a vertex; the answer adds it once a vertex.
        0x1c uiWriteSize: u32,
        /// The bytes from one destination vertex to the next.
        0x20 uiDestinationStride: u32,
        /// The element pack's last word, which these converters do not read.
        0x24 uiLast: u32,
        /// The element pack's byte, which these converters do not read.
        0x28 ucFlag: u8,
        0x29 padding_29: [u8; 3],
        /// Where the first vertex's element is written.
        0x2c pDestination: u32,
    }

    /// An entry of a shader declaration's stream (0x1c bytes, as `00e76320` constructs it), as far as
    /// read.
    pub struct DeclarationEntry / DeclarationEntryImage: 0x10 {
        0x00 unknown_00: u32,
        /// The entry's offset in a vertex.
        0x04 uiOffset: u32,
        /// The usage: -1 none, 0 positions, 1 and 2 skin weights and bone indices, 3 normals, 4
        /// colours, 5 to 12 texture sets, 13 and 14 binormals and tangents, negative ones the
        /// additional data's streams.
        0x08 uiUsage: u32,
        /// The type (0x11: unused).
        0x0c uiType: u32,
    }

    /// `NiGeometryBufferData` (Xbox PDB), as far as read.
    pub struct GeometryBufferData / GeometryBufferDataImage: 0x2c {
        0x00 unknown_00: [u32; 5],
        /// `m_bSoftwareVP` (Xbox PDB).
        0x14 m_bSoftwareVP: u8,
        0x15 padding_15: [u8; 11],
        /// `m_uiStreamCount` (Xbox PDB).
        0x20 m_uiStreamCount: u32,
        /// `m_puiVertexStride` (Xbox PDB): a stride a stream.
        0x24 m_puiVertexStride: u32,
        /// `m_ppkVBChip` (Xbox PDB): a chip a stream.
        0x28 m_ppkVBChip: u32,
    }

    /// A vertex buffer chip (`NiVBChip`, the Xbox PDB's name), as far as read: what the manager's lock
    /// (`00e8bff0`: the buffer, the offset, the size, the flags) takes.
    pub struct VBChip / VBChipImage: 0x18 {
        0x00 unknown_00: [u32; 2],
        /// The Direct3D vertex buffer.
        0x08 pVB: u32,
        /// The chip's offset in the buffer.
        0x0c uiOffset: u32,
        /// The lock flags.
        0x10 uiLockFlags: u32,
        /// The chip's size.
        0x14 uiSize: u32,
    }

    /// `NiSkinPartition::Partition` (Xbox PDB), as far as read.
    pub struct SkinPartition / SkinPartitionImage: 0x2c {
        0x00 vtable: u32,
        /// `m_pusBones` (Xbox PDB).
        0x04 m_pusBones: u32,
        /// `m_pfWeights` (Xbox PDB).
        0x08 m_pfWeights: u32,
        /// `m_pusVertexMap` (Xbox PDB): the 16-bit index of each partition vertex in the data.
        0x0c m_pusVertexMap: u32,
        /// `m_pucBonePalette` (Xbox PDB).
        0x10 m_pucBonePalette: u32,
        0x14 unknown_14: [u32; 2],
        /// The partition's vertex count.
        0x1c m_usVertices: u16,
        0x1e unknown_1e: [u16; 3],
        /// The bones a vertex has (1 to 4).
        0x24 m_usBonesPerVertex: u16,
        0x26 padding_26: u16,
        /// The partition's buffer data.
        0x28 m_pkBuffData: u32,
    }

    /// The renderer's vertex buffer manager, as far as read: what its lock (`00e8bff0`) keeps until the
    /// unlock: the staging block the packers write, the address the buffer's lock answered and the size.
    pub struct VertexBufferManager / VertexBufferManagerImage: 0x98 {
        0x00 unknown_00: [u32; 16],
        /// The staging block and its capacity.
        0x40 pStaging: u32,
        0x44 uiStagingCapacity: u32,
        /// The address the vertex buffer's lock answered, and the bytes locked.
        0x48 pLocked: u32,
        0x4c uiLockedSize: u32,
        0x50 unknown_50: [u32; 12],
        /// The manager's lock (a `CRITICAL_SECTION`, 0x18 bytes), held from the lock to the unlock.
        0x80 kLock: [u32; 6],
    }
}

image! {
    /// `NiBound` (Xbox PDB): the centre and the radius.
    pub struct Bound / BoundImage: 0x10 {
        /// `m_kCenter` (Xbox PDB).
        0x00 m_kCenter: [u32; 3],
        /// `m_fRadius` (Xbox PDB).
        0x0c m_fRadius: u32,
    }

    /// `NiGeomMorpherController` (Xbox PDB), 0x44 bytes, as far as read.
    pub struct MorpherController / MorpherControllerImage: 0x44 {
        0x00 vtable: u32,
        0x04 unknown_04: u32,
        /// `NiTimeController`'s flags (bit 5: a forced update).
        0x08 m_uFlags: u8,
        0x09 unknown_09: [u8; 31],
        /// The last scaled time.
        0x28 m_fScaledTime: u32,
        /// `m_pkTarget` (Xbox PDB): the geometry.
        0x2c m_pkTarget: u32,
        0x30 unknown_30: u32,
        /// `m_uFlags` (Xbox PDB, the morpher's own 16 bits).
        0x34 m_uMorpherFlags: u16,
        0x36 padding_36: u16,
        /// `m_spMorphData` (Xbox PDB).
        0x38 m_spMorphData: u32,
        /// `m_pkInterpItems` (Xbox PDB): 8 bytes an item, the interpolator then the weight.
        0x3c m_pkInterpItems: u32,
        /// `m_bNeedPreDisplay`, `m_bIgnoreBaseTarget`, `m_bAlwaysUpdate`, `m_bBoundCalculated` (Xbox
        /// PDB).
        0x40 m_bNeedPreDisplay: u8,
        0x41 m_bIgnoreBaseTarget: u8,
        0x42 m_bAlwaysUpdate: u8,
        0x43 m_bBoundCalculated: u8,
    }

    /// `NiMorphData` (Xbox PDB), as far as read.
    pub struct MorphData / MorphDataImage: 0x18 {
        0x00 vtable: u32,
        0x04 m_uiRefCount: u32,
        /// `m_uiNumTargets` (Xbox PDB).
        0x08 m_uiNumTargets: u32,
        /// `m_uiNumVertsPerTarget` (Xbox PDB).
        0x0c m_uiNumVertsPerTarget: u32,
        /// `m_aMorphTargets` (Xbox PDB): 16 bytes a target, its vertices first.
        0x10 m_aMorphTargets: u32,
        /// `m_bRelativeTargets` (Xbox PDB).
        0x14 m_bRelativeTargets: u8,
        0x15 padding_15: [u8; 3],
    }
}

image! {
    /// `BSDismemberSkinInstance` (Xbox PDB): `NiSkinInstance` (0x34 bytes) and its partitions.
    pub struct DismemberSkinInstance / DismemberSkinInstanceImage: 0x40 {
        0x00 vtable: u32,
        0x04 m_uiRefCount: u32,
        /// `m_spSkinData` (Xbox PDB): its word at +0x44 is the bone count.
        0x08 m_spSkinData: u32,
        /// `m_spSkinPartition` (Xbox PDB).
        0x0c m_spSkinPartition: u32,
        /// `m_pkRootParent` (Xbox PDB).
        0x10 m_pkRootParent: u32,
        /// `m_ppkBones` (Xbox PDB): a pointer a bone.
        0x14 m_ppkBones: u32,
        /// `m_uiFrameID` (Xbox PDB), -1 when constructed.
        0x18 m_uiFrameID: u32,
        /// Words the constructor clears.
        0x1c unknown_1c: u32,
        0x20 unknown_20: u32,
        0x24 unknown_24: u32,
        0x28 unknown_28: u32,
        /// The one word the constructor leaves as it was.
        0x2c unknown_2c: u32,
        0x30 unknown_30: u32,
        /// `uiPartitionDataArraySize` (Xbox PDB).
        0x34 uiPartitionDataArraySize: u32,
        /// `pPartitionDataArray` (Xbox PDB): 4 bytes a partition (enabled byte, state change byte,
        /// body part word).
        0x38 pPartitionDataArray: u32,
        /// `bVisiblePartitions` (Xbox PDB).
        0x3c bVisiblePartitions: u8,
        0x3d padding_3d: [u8; 3],
    }

    /// `BSPackedAdditionalGeometryData` (Xbox PDB): `NiAdditionalGeometryData` (0x2c bytes) and two
    /// words.
    pub struct PackedAdditionalGeometryData / PackedAdditionalGeometryDataImage: 0x34 {
        0x00 vtable: u32,
        0x04 unknown_04: [u32; 10],
        /// `m_uiShaderDeclarationIndex` (Xbox PDB).
        0x2c m_uiShaderDeclarationIndex: u32,
        /// `m_uiVertexStride` (Xbox PDB).
        0x30 m_uiVertexStride: u32,
    }

    /// `NiBSPackedAGDDataBlock` (Xbox PDB), `NiAGDDataBlock`'s layout.
    pub struct PackedDataBlock / PackedDataBlockImage: 0x10 {
        0x00 vtable: u32,
        /// `m_uiDataBlockSize` (Xbox PDB).
        0x04 m_uiDataBlockSize: u32,
        /// `m_pucDataBlock` (Xbox PDB).
        0x08 m_pucDataBlock: u32,
        /// `m_bOwnData` (Xbox PDB).
        0x0c m_bOwnData: u8,
        /// `m_bBSHeap` (Xbox PDB): the buffer is on the BS heap, not the renderer's.
        0x0d m_bBSHeap: u8,
        0x0e padding_0e: [u8; 2],
    }
}

image! {
    /// `NiStream` (Xbox PDB), as far as `NiGeometryData`'s load and save read it.
    pub struct Stream / StreamImage: 0x254 {
        0x000 vtable: u32,
        /// The header's version word, which the loader compares with 0x13 and 0x1b.
        0x004 m_uiHeaderVersion: u32,
        0x008 unknown_008: [u32; 52],
        /// `m_uiNifFileVersion` (Xbox PDB).
        0x0d8 m_uiNifFileVersion: u32,
        0x0dc unknown_0dc: u32,
        /// The file's name (the loader's warning prints it).
        0x0e0 m_acFileName: [u8; 0x16c],
        /// `m_pkIstr` and `m_pkOstr` (Xbox PDB): the binary streams read and written.
        0x24c m_pkIstr: u32,
        0x250 m_pkOstr: u32,
    }

    /// `NiBinaryStream` (Xbox PDB), as far as read: its position and its read and write functions.
    pub struct BinaryStream / BinaryStreamImage: 0x10 {
        0x0 vtable: u32,
        /// The position, moved on by each transfer's answer.
        0x4 m_uiPosition: u32,
        /// `m_pfnRead` and `m_pfnWrite` (Xbox PDB): `(binary, buffer, bytes, &element size, count)`.
        0x8 m_pfnRead: u32,
        0xc m_pfnWrite: u32,
    }
}
