#pragma description Diablo IV Material definition (base/meta/<id>, .mat)
#pragma magic [ EF BE AD DE ] @ 0x00
#pragma endian little

// Offsets in a definition count from its SNO ID field.
const u32 BASE = 0x10;

// Known roles from D4AssetBrowser. Other numbers exist.
enum Slot : u32 {
    BaseColor = 1, Normal = 3, BaseColor11 = 11, BaseColor13 = 13, BaseColor19 = 19,
    Normal47 = 47, Normal48 = 48, DyeMask = 54, DyeRamp = 56, Roughness = 62, Metallic = 63,
    AO = 81, Emissive = 86, MaskPrimary = 96, Noise = 97, Translucency = 104, DyeMask2 = 108,
    Roughness112 = 112, Roughness113 = 113, SkinMask = 145,
    DetailNormal1 = 212, DetailNormal2 = 213, DetailNormal3 = 214,
    DetailRoughness1 = 218, DetailRoughness2 = 219, DetailRoughness3 = 220,
};

struct Texture {           // 48 bytes
    Slot slot;
    padding[4];
    s32 texture;           // SNO ID, -1: none
    padding[36];
};

struct Material {
    u32 magic;
    padding[12];
    u32 id;
    padding[12];
    s32 shader_map;        // SNO ID
    padding[20];
    u32 offset;
    u32 size;
    Texture textures[size / 48] @ BASE + offset;
};

Material material @ 0x00;
