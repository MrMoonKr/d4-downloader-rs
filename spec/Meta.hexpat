#pragma description Diablo IV asset definition of any type (base/meta/<id>)
#pragma magic [ EF BE AD DE ] @ 0x00
#pragma endian little
#pragma array_limit 0x1000000

import std.mem;

struct Meta {
    u32 magic;
    padding[12];
    u32 id;                // SNO ID. Array offsets count from here
    u32 fields[(std::mem::size() - 20) / 4];  // an array is 0, 0, offset, size in bytes
};

Meta meta @ 0x00;
