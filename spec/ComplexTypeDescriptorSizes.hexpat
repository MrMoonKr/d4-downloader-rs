#pragma description Diablo IV ComplexTypeDescriptorSizes.dat (sizes and fields of definition types)
#pragma magic [ DE CC BB AA ] @ 0x00
#pragma endian little
#pragma array_limit 0x100000
#pragma pattern_limit 0x100000

import std.mem;

struct Entry {
    u32 type;              // hash of the type's name
    u32 field;             // hash of the field's name. 0: the type itself
    u32 value;             // offset of the field, or size of the type
};

u32 magic @ 0x00;
Entry entries[(std::mem::size() - 4) / 12] @ 0x04;
