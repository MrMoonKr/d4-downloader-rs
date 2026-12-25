#pragma description Diablo IV EncryptedSNOs.dat (SNO ID -> encryption key name)
#pragma magic [ 4D 33 BF 4C ] @ 0x00
#pragma endian little
#pragma array_limit 0x10000
#pragma pattern_limit 0x100000

import std.io;

struct Entry {
    u32 type;              // type number: see Type in CoreTOC.hexpat
    u32 id;                // SNO ID; its name is blank in CoreTOC.dat
    u64 key [[format("format_key")]];  // the name is in EncryptedNameDict-<key>.dat
} [[format("format_entry")]];

fn format_key(u64 key) {
    return std::format("0x{:016x}", key);
};

fn format_entry(ref Entry e) {
    return std::format("{} (type {}): 0x{:016x}", e.id, e.type, e.key);
};

struct File {
    u32 magic;
    u32 count;
    Entry entries[count];
};

File file @ 0x00;
