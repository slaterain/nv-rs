//! PC layouts of the sky's classes, as the translations declare them.

use crate::image;

image! {
    /// `Clouds` (Xbox PDB), 0x5c bytes (`Sky::Initialize` allocates 0x5c).
    pub struct Clouds / CloudsImage: 0x5C {
        0x00 vtable: u32,
        0x04 spRoot: u32,
        0x08 spClouds: [u32; 4],
        0x18 spTransTexture: [u32; 4],
        0x28 pColors: [u32; 12],
        0x58 usNumLayers: u16,
        0x5a bForceUpdate: u8,
        0x5b _pad: u8,
    }

    /// `Moon` (Xbox PDB), 0x7c bytes.
    pub struct Moon / MoonImage: 0x7C {
        0x00 vtable: u32,
        0x04 spRoot: u32,
        0x08 spMoonNode: u32,
        0x0c spShadowNode: u32,
        0x10 spMoonMesh: u32,
        0x14 spShadowMesh: u32,
        /// Eight `BSStringT<char>` (8 bytes each).
        0x18 strTextures: [u32; 16],
        0x58 fAngleFadeStart: u32,
        0x5c fAngleFadeEnd: u32,
        0x60 fAngleShadowEarlyFade: u32,
        0x64 fSpeed: u32,
        0x68 fZOffset: u32,
        0x6c iSize: u32,
        0x70 eUpdateMoonTexture: u32,
        0x74 fPos: u32,
        0x78 fLastPosUpdate: u32,
    }

    /// `Stars` (Xbox PDB), 0x10 bytes.
    pub struct Stars / StarsImage: 0x10 {
        0x00 vtable: u32,
        0x04 spRoot: u32,
        0x08 spStars: u32,
        0x0c fAlpha: f32,
    }

    /// `Precipitation` (Xbox PDB), 0x18 bytes.
    pub struct Precipitation / PrecipitationImage: 0x18 {
        0x00 vtable: u32,
        0x04 spCurrentPrecipRoot: u32,
        0x08 spLastPrecipRoot: u32,
        0x0c pParent: u32,
        0x10 fBirthRate: f32,
        0x14 pQueuedModel: u32,
    }

    /// `Atmosphere` (Xbox PDB), 0x1c bytes.
    pub struct Atmosphere / AtmosphereImage: 0x1C {
        0x00 vtable: u32,
        0x04 spRoot: u32,
        0x08 spAtmosphere: u32,
        0x0c spFog: u32,
        0x10 spSkyQuadNode: u32,
        0x14 spSkyQuad: u32,
        0x18 bUpdateFogDistance: u8,
        0x19 _pad0: [u8; 3],
    }
}
