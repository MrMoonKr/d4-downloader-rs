#pragma description Diablo IV Anim payload (base/payload/<id>, .ani)
#pragma endian little
#pragma pattern_limit 0x1000000

import std.mem;

const u32 START = 0x20;    // payload_offset of the permutation to show: see Anim.hexpat

// Keys are wider when frames is more than 255. The format of the first translation curve, never 0, is then
// in bytes 2 and 3, which are otherwise padding.
const u32 CURVES = std::mem::read_unsigned(START + 168, 4);
const u32 FIRST = std::mem::read_unsigned(CURVES + 8, 4);
const bool LONG = std::mem::read_unsigned(FIRST + 2, 2) != 0;

struct Vector {
    float x, y, z;
};

struct Quaternion {
    s16 x, y, z, w;        // / 32767
};

struct TranslationKeys {
    if (LONG) {
        u16 count;
        u16 format;
    } else {
        u8 count;
        u8 format;
        padding[2];
    }
    Vector base;
    if (count > 1) {       // a single key is just base
        if (LONG)
            u16 frames[count];
        else
            u8 frames[count];
        padding[(4 - $ % 4) % 4];
        Vector keys[count];  // added to base
    }
};

struct RotationKeys {
    u16 count;
    if (LONG)
        u16 frames[count];
    else
        u8 frames[count - 1];  // the first key is at frame 0
    padding[$ % 2];
    Quaternion keys[count];
};

struct ScaleKeys {
    if (LONG) {
        u16 count;
        u16 format;
        u16 frames[count];
    } else {
        u8 count;
        u8 format;
        u8 frames[count];
    }
    padding[(4 - $ % 4) % 4];
    Vector keys[count];
};

struct Array<T, auto STRIDE> {
    padding[8];
    u32 offset;            // from the start of the file
    u32 size;              // in bytes
    T items[size / STRIDE] @ offset;
};

struct Curve<T> {
    padding[8];
    u32 offset;
    u32 size;
    if (size > 0)          // empty: the bone keeps its rest pose
        T data @ offset;
};

struct Permutation {
    Array<u32, 4> bones;   // name hashes
    Array<u8, 1> unknown[9];
    Array<Curve<TranslationKeys>, 16> translations;  // one per bone, as the next two
    Array<Curve<RotationKeys>, 16> rotations;
    Array<Curve<ScaleKeys>, 16> scales;
};

u32 id @ 0x00;
Permutation permutation @ START;
