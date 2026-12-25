#pragma description Diablo IV Texture definitions (base/Texture-*.dat)
#pragma magic [ F5 00 CF 44 ] @ 0x00
#pragma endian little

import std.core;
import std.math;

// Textures shown, from the first. The file has about 147,000.
const u32 SHOW = 100;

// Known formats from D4AssetBrowser. Other numbers exist.
enum Format : u32 {
    BC4_9 = 9, BC1_10 = 10, BC4 = 41, BC5 = 42, BC1_46 = 46, BC1 = 47, BC3_or_BC1 = 49, BC7 = 50,
};

struct Array<T, auto STRIDE> {
    padding[8];
    u32 offset;            // from the texture's SNO ID field
    u32 size;              // in bytes
    T items[size / STRIDE] @ addressof(parent) + offset;
};

struct Mip {
    u32 offset;            // in base/payload/<id>. Starts again at 0 for base/paylow/<id>
    u32 size;
};

struct Rect {              // 0 to 1
    float left, top, right, bottom;
};

struct Frame {             // 36 bytes
    u32 image;             // image handle: see 2D_table.hexpat
    Rect rect;
    Rect trimmed;
};

struct Texture {
    u32 id;                // SNO ID
    padding[8];
    Format format;
    u16 volume_x;
    u16 volume_y;
    u16 width;
    u16 height;
    u32 depth;
    u8 unknown[4];
    u32 import_flags;
    padding[4];
    float average_color[4];
    padding[8];
    Array<Mip, 8> mips;
    Array<Frame, 36> frames;
};

struct Entry {
    u32 id;                // SNO ID
    u32 size;              // of the data
};

struct Header {
    u32 magic;
    u32 count;
    Entry entries[std::math::min(count, SHOW)];
};

Header header @ 0x00;

struct Data {
    padding[8];
    Texture data;
    $ = addressof(data) + header.entries[std::core::array_index()].size;
    padding[(8 - $ % 8) % 8];
};

Data data[std::math::min(header.count, SHOW)] @ 8 + 8 * header.count;
