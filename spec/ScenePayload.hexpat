#pragma description Diablo IV Scene payload (base/payload/<id>, .scn)
#pragma endian little
#pragma array_limit 0x1000000
#pragma pattern_limit 0x1000000

struct Header {
    u32 id;                // SNO ID
    padding[4];
    u32 blocks;            // arrays in the file
    u32 size;              // of the file
    padding[16];
};

struct Box {
    float center[3];       // y is up
    float half_size[3];    // -FLT_MAX: empty
};

struct Tile {              // 72 bytes
    Box boxes[2];
    u32 index;
    padding[4];
    u32 unknown;
    padding[4];
    u32 hash;
    u32 unknown2;
} [[static]];

struct TileData {
    padding[8];
    u32 offset;            // from the start of the file
    u32 size;
    u8 data[size] @ offset;  // unknown: starts with offsets of 8 bytes, which count from its start
};

struct Scene {             // 72 bytes
    padding[8];
    u32 tiles_offset;
    u32 tiles_size;
    padding[8];
    u32 data_offset;
    u32 data_size;
    padding[8];
    u32 unknown_offset;
    u32 unknown_size;      // 0, or 73808 bytes for each tile
    u32 hash;
    u32 unknown1;
    u32 unknown2;
    float size_x;
    float size_z;
    padding[4];
    Tile tiles[tiles_size / 72] @ tiles_offset;
    TileData data[data_size / 16] @ data_offset;  // in the order of tiles
    u8 unknown[unknown_size] @ unknown_offset;
};

Header header @ 0x00;
Scene scene @ 0x20;
