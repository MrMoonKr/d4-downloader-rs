#pragma description Diablo IV EncryptedNameDict-0x<key>.dat (names of encrypted assets)
#pragma magic [ 67 45 CD AB ] @ 0x00
#pragma endian little
#pragma array_limit 0x10000
#pragma pattern_limit 0x100000

struct Asset {
    u32 type;              // type number: see Type in CoreTOC.hexpat
    u32 id;                // SNO ID
};

struct Name {
    char name[];
} [[inline]];

struct File {
    u32 magic;
    u32 count;
    Asset assets[count];
    Name names[count];     // in the order of assets
};

File file @ 0x00;
