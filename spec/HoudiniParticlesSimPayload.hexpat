#pragma description Diablo IV HoudiniParticlesSim payload (base/payload/<id>, .hps)
#pragma endian little
#pragma array_limit 0x1000000
#pragma pattern_limit 0x1000000

struct Header {
    u32 id;                // SNO ID
    padding[4];
    u32 blocks;            // arrays in the file: 2, and 7 for each particle
    u32 size;              // of the file
    padding[16];
};

enum Kind : u16 {
    Birth = 0, Death = 1,
};

struct Event {
    u16 particle;
    Kind kind;
    float time;            // in seconds
} [[static]];

struct Position {
    float time;
    float x, y, z;
} [[static]];

struct Rotation {
    float time;
    float x, y, z, w;
} [[static]];

struct Scalar {
    float time;
    float value;
} [[static]];

struct Integer {
    float time;
    s32 value;
} [[static]];

struct Vector {
    float time;
    float values[3];
} [[static]];

struct Keys<T> {
    padding[8];
    u32 offset;            // from the start of the file
    u32 size;              // in bytes
    T keys[size / sizeof(T)] @ offset;
};

struct Particle {          // each from birth to death
    Keys<Position> position;
    Keys<Integer> unknown1;  // mostly -1
    Keys<Scalar> unknown2;   // 0 to about 1.9: probably the scale
    Keys<Vector> unknown3;   // 1, 1, 1 in all files seen
    Keys<Rotation> rotation;
    Keys<Scalar> unknown5;   // 0 in all files seen
    Keys<Scalar> unknown6;   // 1 in all files seen
};

Header header @ 0x00;
Event events[2 * ((header.blocks - 2) / 7)] @ 0x20;  // by time
Particle particles[(header.blocks - 2) / 7] @ 0x20 + sizeof(events);
