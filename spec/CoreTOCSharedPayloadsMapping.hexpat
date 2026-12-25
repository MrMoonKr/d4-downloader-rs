#pragma description Diablo IV CoreTOCSharedPayloadsMapping.dat (SNO ID -> SNO ID that has the data)
#pragma magic [ 03 00 BA AB ] @ 0x00
#pragma endian little
#pragma array_limit 0x100000
#pragma pattern_limit 0x100000

struct Shared {            // for base/payload/<id> and base/paylow/<id>
    u32 id;
    u32 source;
};

struct SharedChild {       // for base/child/<id>-<n>
    u32 id;
    u32 n;
    u32 source_id;
    u32 source_n;
};

struct File {
    u32 magic;
    u32 count;
    Shared payloads[count];
    u32 child_count;
    SharedChild children[child_count];
};

File file @ 0x00;
