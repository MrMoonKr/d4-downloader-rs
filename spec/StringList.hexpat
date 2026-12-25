#pragma description Diablo IV StringList definitions (base/StringList-*.dat)
#pragma magic [ F5 00 CF 44 ] @ 0x00
#pragma endian little

import std.core;
import std.math;

// Lists shown, from the first. The file has about 63,000.
const u32 SHOW = 20;

struct Text {
    padding[8];
    u32 offset;            // from the list's SNO ID field
    u32 size;              // with the ending 0
    char text[size] @ addressof(parent.parent) + offset;
};

struct String {            // 40 bytes
    Text label;
    Text text;             // UTF-8
    u32 label_hash;
    padding[4];
};

struct StringList {
    u32 id;                // SNO ID
    padding[12];
    u32 offset;            // from the SNO ID field
    u32 size;
    String strings[size / 40] @ addressof(this) + offset;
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
    StringList data;
    $ = addressof(data) + header.entries[std::core::array_index()].size;
    padding[(8 - $ % 8) % 8];
};

Data data[std::math::min(header.count, SHOW)] @ 8 + 8 * header.count;
