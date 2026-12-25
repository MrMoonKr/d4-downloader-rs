#pragma description Diablo IV MarkerSet payload (base/payload/<id>, .mrk)
#pragma endian little
#pragma array_limit 0x1000000
#pragma pattern_limit 0x1000000

import std.mem;

// Some files hold other data first, or between chunks, which only base/meta/<id> tells apart. If nothing or
// too little shows, set this to an offset from there: the array of 40 bytes at 0x58 (its offset counts from
// 0x10) has one for each chunk, at +8.
const u32 START = 0x20;

struct Header {
    u32 id;                // SNO ID
    padding[4];
    u32 blocks;            // arrays in the file
    u32 size;              // of the file
    padding[16];
};

struct Instance {          // 88 bytes
    float rotation[4];     // x, y, z, w
    float position[3];
    float scale[3];
    float center[3];       // of the bounding box
    float half_size[3];
    u32 unknown[4];
    s32 marker_set;        // SNO ID of the marker set it comes from: often another than this file's
    u32 marker;            // probably its number there
} [[static]];

struct Model {             // 64 bytes
    u32 appearance;        // SNO ID
    u32 unknown1;
    s32 unknown2;
    padding[4];
    u32 unknown3;
    padding[12];
    u32 offset;            // from the start of the file
    u32 size;              // in bytes
    u32 unknown4;
    padding[20];
    Instance instances[size / 88] @ offset;
};

// The instances of the first model follow the last model, so its offset tells how many models there are.
fn is_chunk(u32 at) {
    if (at + 64 > std::mem::size())
        return false;
    u32 offset = std::mem::read_unsigned(at + 32, 4);
    u32 size = std::mem::read_unsigned(at + 36, 4);
    return offset > at && (offset - at) % 64 == 0 && size > 0 && size % 88 == 0 && offset + size <= std::mem::size();
};

struct Chunk {
    Model models[(std::mem::read_unsigned($ + 32, 4) - $) / 64];
    $ = models[sizeof(models) / 64 - 1].offset + models[sizeof(models) / 64 - 1].size;
};

Header header @ 0x00;
Chunk chunks[while(is_chunk($))] @ START;
