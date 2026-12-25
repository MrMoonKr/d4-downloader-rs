#pragma description Diablo IV Texture payload (base/payload/<id> and base/paylow/<id>, .tex)
#pragma endian little
#pragma array_limit 0x10000000
#pragma pattern_limit 0x1000000

import std.core;
import std.math;
import std.mem;

// The file is pixels only, with no header. Copy these from the texture in base/Texture-*.dat: see
// Texture.hexpat. A width of 0 shows nothing.
const u32 FORMAT = 47;
const u32 WIDTH = 0;
const u32 HEIGHT = 0;
const u32 LEVEL = 0;       // mips before this file: 0 for payload, those in payload for paylow

// Bytes of a pixel, for the formats that are not in blocks of 4x4 pixels.
fn pixel_bytes() {
    match (FORMAT) {
        (0 | 45): return 4;
        (6): return 2;
        (7 | 23): return 1;
        (25): return 8;
        (26): return 16;
        (_): return 0;
    }
};

// Bytes of a block of 4x4 pixels: BC1 and BC4 take 8, the others 16.
fn block_bytes() {
    match (FORMAT) {
        (9 | 10 | 41 | 46 | 47): return 8;
        (_): return 16;
    }
};

const u32 PIXEL = pixel_bytes();
const u32 BLOCK = block_bytes();

struct Row {
    u8 data[parent.pitch];
};

// Cube maps (six images one after another) and 3D textures do not follow this: only their first image is right.
struct Mip {
    u32 level = LEVEL + std::core::array_index();
    u32 width = std::math::max(1, WIDTH >> level);
    u32 height = std::math::max(1, HEIGHT >> level);
    u32 columns = PIXEL > 0 ? width : (width + 3) / 4;    // pixels, or blocks
    u32 rows = PIXEL > 0 ? height : (height + 3) / 4;
    u32 row_bytes = columns * (PIXEL > 0 ? PIXEL : BLOCK);
    u32 pitch = (row_bytes + 255) / 256 * 256;            // a row is padded to 256 bytes
    Row pixels[rows] [[static]];
};

Mip mips[while(WIDTH > 0 && !std::mem::eof())] @ 0x00;
