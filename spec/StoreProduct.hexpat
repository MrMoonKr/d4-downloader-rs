#pragma description Diablo IV StoreProduct definition (base/meta/<id>, .prd)
#pragma magic [ EF BE AD DE ] @ 0x00
#pragma endian little

// Offsets in a definition count from its SNO ID field.
const u32 BASE = 0x10;

struct StoreProduct {
    u32 magic;
    padding[12];
    u32 id;
    padding[20];
    u32 offset;
    u32 size;
    s32 products[size / 4] @ BASE + offset;  // SNO IDs of the products in a bundle
    padding[68];
    s32 contents[13];      // SNO IDs, -1: none. The position tells the kind: 0 is an Item,
                           // 2 an Emote, 3 a MarkingShape, 5 an Emblem, 6 an Actor, ...
};

StoreProduct product @ 0x00;
