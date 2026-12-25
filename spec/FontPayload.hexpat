#pragma description Diablo IV Font payload (base/payload/<id>, .fnt)
#pragma endian little

struct Header {
    u32 id;                // SNO ID
    padding[4];
    u32 blocks;            // arrays in the file
    u32 size;              // of the file
    padding[16];
};

struct Table {
    char tag[4];
    be u32 checksum;
    be u32 offset;         // from the start of the font
    be u32 length;
    u8 data[length] @ addressof(parent) + offset;
};

struct Font {              // an OpenType or TrueType file as it is: cut it out from here to use it
    char type[4];          // OTTO, or 00 01 00 00 for TrueType
    be u16 count;
    be u16 search_range;
    be u16 entry_selector;
    be u16 range_shift;
    Table tables[count];
};

Header header @ 0x00;
Font font @ 0x20;
