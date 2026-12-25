#pragma description Diablo IV Shader payload (base/payload/<id>, .shd)
#pragma endian little
#pragma array_limit 0x1000000
#pragma pattern_limit 0x1000000

import std.mem;

// Offsets count from here.
const u32 BASE = 0x20;

struct Header {
    u32 id;                // SNO ID
    padding[4];
    u32 blocks;            // arrays in the file: 0
    u32 size;              // of the header only
    padding[16];
};

struct Part {              // DXIL holds the code, ISG1 and OSG1 the inputs and outputs
    char name[4];
    u32 size;
    u8 data[size];
};

struct PartRef {
    u32 offset;            // from the start of the container
    Part part @ addressof(parent) + offset;
};

struct Container {         // a DXBC file as dxc and other tools read it
    char magic[4];
    u8 digest[16];
    u32 version;
    u32 size;
    u32 count;
    PartRef parts[count];
};

struct Code {
    if (std::mem::read_unsigned($, 4) != 0x43425844) {  // libraries have the container only
        u32 unknown1;
        padding[44];
        u32 size;          // of the container
        u32 unknown2;
    }
    Container container;
};

struct Slot {
    u32 offset;
    u32 size;
    if (size > 0)
        Code code @ BASE + offset;
};

struct Shader {            // 64 bytes. A size of 0: not used
    Slot vertex;
    Slot unknown1;
    Slot pixel;
    Slot unknown3;
    Slot compute;
    Slot unknown5;
    Slot library;
    Slot unknown7;
};

struct Group {
    u32 count;
    u32 offset;
    Shader shaders[count] @ BASE + offset;
};

Header header @ 0x00;
// The shaders of the first group follow the last group, so its offset tells how many groups there are.
Group groups[std::mem::read_unsigned(BASE + 4, 4) / 8] @ BASE;
