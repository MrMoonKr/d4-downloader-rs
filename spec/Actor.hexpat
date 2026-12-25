#pragma description Diablo IV Actor definition (base/meta/<id>, .acr)
#pragma magic [ EF BE AD DE ] @ 0x00
#pragma endian little

struct Actor {
    u32 magic;
    padding[12];
    u32 id;
    padding[16];
    s32 appearance;        // SNO ID
};

Actor actor @ 0x00;
