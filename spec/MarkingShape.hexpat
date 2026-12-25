#pragma description Diablo IV MarkingShape definition (base/meta/<id>, .msh)
#pragma magic [ EF BE AD DE ] @ 0x00
#pragma endian little

enum Class : s32 {
    Any = -1, Sorcerer = 0, Druid = 1, Barbarian = 2, Rogue = 3, Necromancer = 4,
    Spiritborn = 5, Paladin = 6, Warlock = 7,
};

struct MarkingShape {
    u32 magic;
    padding[12];
    u32 id;
    padding[4];
    Class player_class;
    padding[8];
    u32 icon;              // image handle: see 2D_table.hexpat. 0: none
    s32 face_mask;         // SNO IDs, -1: none
    s32 body_mask;
    s32 color;
    u32 unknown;
};

MarkingShape marking @ 0x00;
