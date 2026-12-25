#pragma description Diablo IV base/Misc/2D_table.dat (image handle -> texture, frame)
#pragma magic [ 05 00 CC BB ] @ 0x00
#pragma endian little
#pragma array_limit 0x100000
#pragma pattern_limit 0x100000

import std.mem;

struct Image {
    u32 image;             // image handle, as used by items and markings
    u32 texture;           // SNO ID
    u32 frame;             // index in the texture's frames: see Texture.hexpat
};

u32 magic @ 0x00;
Image images[(std::mem::size() - 4) / 12] @ 0x04;
