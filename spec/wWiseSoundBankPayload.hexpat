#pragma description Diablo IV wWiseSoundBank payload (base/payload/<id>, .wsb)
#pragma endian little
#pragma array_limit 0x1000000
#pragma pattern_limit 0x1000000

import std.mem;

struct Header {
    u32 id;                // SNO ID
    padding[4];
    u32 blocks;            // arrays in the file
    u32 size;              // of the file
    padding[16];
};

struct Media {
    u32 id;
    u32 offset;            // from the start of the data in DATA
    u32 size;
} [[static]];

struct BankHeader {
    u32 version;           // 154
    u32 id;
    u32 language;
    u32 unknown[(parent.size - 12) / 4];
};

struct Object {
    u8 type;               // 2: sound, 3: action, 4: event, 5: random or sequence, 10 to 13: music, ...
    u32 size;              // of what follows
    u32 id;
    u8 data[size - 4];
};

struct Hierarchy {
    u32 count;
    Object objects[count];
};

struct Section {
    char tag[4];
    u32 size;
    u32 start = $;
    if (tag == "BKHD")
        BankHeader header;
    else if (tag == "DIDX")
        Media media[size / 12];
    else if (tag == "HIRC")
        Hierarchy hierarchy;
    else
        u8 data[size];     // DATA: the .wem files, each starting with RIFF
    $ = start + size;
};

Header header @ 0x00;
// A Wwise .bnk file as it is: cut it out from here to use it. The 0s before it are padding.
Section sections[while(!std::mem::eof())] @ 0x800;
