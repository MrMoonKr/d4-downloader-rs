#pragma description Diablo IV Anim definition (base/meta/<id>, .ani)
#pragma magic [ EF BE AD DE ] @ 0x00
#pragma endian little

// Offsets in a definition count from its SNO ID field.
const u32 BASE = 0x10;

struct Permutation {       // 376 bytes
    padding[8];
    float frame_rate;
    padding[28];
    u32 bones;
    padding[12];
    u32 payload_offset;    // in base/payload/<id>: see AnimPayload.hexpat
    u32 payload_size;      // of the header only: 208
    padding[188];
    u32 frames;
    padding[120];
};

struct Anim {
    u32 magic;
    padding[12];
    u32 id;
    padding[32];
    s32 appearance;        // SNO ID
    padding[8];
    u32 offset;
    u32 size;
    Permutation permutations[size / 376] @ BASE + offset;
};

Anim anim @ 0x00;
