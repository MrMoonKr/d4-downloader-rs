#pragma description Diablo IV Appearance definition (base/meta/<id>, .app)
#pragma magic [ EF BE AD DE ] @ 0x00
#pragma endian little

// Offsets in a definition count from its SNO ID field.
const u32 BASE = 0x10;

struct Array<T, auto STRIDE> {
    padding[8];
    u32 offset;
    u32 size;              // in bytes
    T items[size / STRIDE] @ BASE + offset;
};

struct PayloadRef {        // data in base/payload/<id>
    padding[8];
    u32 offset;            // from the start of that file
    u32 size;              // in bytes
};

enum Semantic : u32 {
    Position = 0, TexCoord0 = 1, TexCoord1 = 2, Color0 = 7, Color1 = 8, Normal = 9,
    Tangent = 10, BlendIndices = 11, BlendWeights = 12,
};

enum Format : u32 {
    R32G32B32_FLOAT = 1, R16G16_SNORM = 2, R8G8B8A8_UINT = 4, R8G8B8A8_UNORM = 5,
    R16G16_FLOAT = 7, PACKED_SNORM4 = 8,
};

struct VertexElement {
    Semantic semantic;
    Format format;
    u32 offset;            // in the vertex
};

struct VertexBuffer {      // 80 bytes
    u32 format;            // 4: static, 6: skinned, others exist
    u32 stride;
    Array<VertexElement, 12> elements;
    Array<u8, 1> unknown1;
    padding[8];
    PayloadRef data;       // data.size / stride vertices
    padding[12];
    u32 optional;          // 1: streamed separately
};

struct IndexBuffer {       // 24 bytes
    PayloadRef data;       // u16 indices
    s32 unknown;
    u32 optional;
};

struct Segment {           // 32 bytes
    Array<u32, 4> bones;   // blend index -> bone
    u32 vertex_count;
    u32 vertex_start;      // in bytes, from the start of the vertex buffer
    u32 index_count;
    u32 index_start;       // in indices. Indices count from vertex_start
};

struct SubObject {         // 240 bytes
    padding[8];
    PayloadRef cloth;      // 720 bytes if it has cloth
    padding[72];
    s32 material;          // index in materials
    u32 name_hash;
    s32 vertex_buffer;     // index in vertex_buffers
    s32 index_buffer;      // index in index_buffers
    padding[88];
    Array<Segment, 32> segments;
    padding[24];
};

struct Lod {               // 40 bytes
    Array<SubObject, 240> sub_objects;
    padding[24];
};

struct Chunk {             // 88 bytes
    float bounds[6];
    Array<Lod, 40> lods;
    Array<VertexBuffer, 80> vertex_buffers;
    Array<IndexBuffer, 24> index_buffers;
    padding[16];
};

struct Hardpoint {         // 44 bytes
    u32 name_hash;
    u32 bone;
    s32 unknown;
    u32 ignore_parent_rotation;
    float rotation[4];     // x, y, z, w
    float position[3];
};

struct Skeleton {          // 416 bytes
    u32 unknown;
    u32 base_bones;
    PayloadRef bones;      // 232 bytes each: base bones, then cloth bones
    u32 cloth_bones;
    padding[284];
    Array<Hardpoint, 44> hardpoints;
    padding[88];
};

struct MaterialSet {       // 72 bytes. SNO IDs, -1: none
    u32 unknown;
    s32 material;
    s32 override_material;
    s32 cloth;
    s32 high_quality_cloth;
    padding[52];
};

struct Material {          // 32 bytes
    u32 name_hash;
    padding[12];
    Array<MaterialSet, 72> sets;
};

struct Appearance {
    u32 magic;
    padding[12];
    u32 id;
    padding[36];
    Array<Chunk, 88> chunks;
    padding[16];
    Array<Skeleton, 416> skeleton;
    padding[88];
    Array<Material, 32> materials;
};

Appearance appearance @ 0x00;
