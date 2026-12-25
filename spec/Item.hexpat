#pragma description Diablo IV Item definition (base/meta/<id>, .itm)
#pragma magic [ EF BE AD DE ] @ 0x00
#pragma endian little

struct Icon {              // image handles: see 2D_table.hexpat. 0: none
    u32 male;
    u32 female;
};

struct Icons {
    Icon sorcerer;
    Icon druid;
    Icon barbarian;
    Icon rogue;
    Icon necromancer;
    Icon spiritborn;
    Icon paladin;
    Icon warlock;
};

struct Item {
    u32 magic;
    padding[12];
    u32 id;
    padding[4];
    s32 actor;             // SNO ID
    s32 item_type;         // SNO ID
    padding[336];
    Icons icons;
};

Item item @ 0x00;
