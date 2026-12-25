#pragma description Diablo IV Appearance payload (base/payload/<id>, .app)
#pragma endian little
#pragma array_limit 0x1000000
#pragma pattern_limit 0x1000000
#pragma loop_limit 0x1000000

import std.mem;
import type.float16;

// The vertex and index buffers fill the file from header.size on, each at a multiple of 16. Only
// base/meta/<id> (Appearance.hexpat) tells their sizes, so here they are found by their contents: normals and
// tangents have a length of 1. Two vertex buffers with no index buffer between them may show as one.

// To show the skeleton, copy these from skeleton.items[0].bones in base/meta/<id>.
const u32 BONE_OFFSET = 0;
const u32 BONE_SIZE = 0;

struct Header {
    u32 id;                // SNO ID
    padding[4];
    u32 blocks;            // arrays before the buffers
    u32 size;              // of the header and those arrays
    padding[16];
};

struct Position {
    float x, y, z;
};

struct Packed {            // / 127
    s8 x, y, z, w;
};

struct Color {
    u8 r, g, b, a;
};

struct TexCoord {
    type::float16 u, v;
};

struct TexCoord32 {
    float u, v;
};

struct Vertex36 {          // static
    Position position;
    Packed normal;
    Color color0;
    Color color1;
    TexCoord texcoord0;
    TexCoord texcoord1;
    Packed tangent;
} [[static]];

struct Vertex44 {          // skinned
    Position position;
    Packed normal;
    Packed tangent;
    Color color0;
    Color color1;
    TexCoord texcoord0;
    TexCoord texcoord1;
    u8 blend_indices[4];   // in the bones of the segment
    u8 blend_weights[4];   // / 255
} [[static]];

struct Vertex44Static {
    Position position;
    Packed normal;
    Color color0;
    Color color1;
    TexCoord texcoords[4];
    Packed tangent;
} [[static]];

struct Vertex52 {          // skinned
    Position position;
    Packed normal;
    Packed tangent;
    Color color0;
    Color color1;
    TexCoord32 texcoord0;
    TexCoord32 texcoord1;
    u8 blend_indices[4];
    u8 blend_weights[4];
} [[static]];

struct Vertex60 {          // static
    Position position;
    Packed normal;
    Color color0;
    Color color1;
    TexCoord32 texcoords[4];
    Packed tangent;
} [[static]];

struct Bone {              // 232 bytes
    padding[32];
    u32 name_hash;
    padding[196];
} [[static]];

fn is_unit(u32 at) {
    s32 x = std::mem::read_signed(at, 1);
    s32 y = std::mem::read_signed(at + 1, 1);
    s32 z = std::mem::read_signed(at + 2, 1);
    s32 square = x * x + y * y + z * z;
    return square >= 14400 && square <= 18000;
};

// Whether a vertex of this size, with its tangent there, can be at this place.
fn is_vertex(u32 at, u32 stride, u32 tangent) {
    if (at + stride > std::mem::size())
        return false;
    if (std::mem::read_unsigned(at + 15, 1) != 0)
        return false;
    if (!is_unit(at + 12))
        return false;
    u32 sign = std::mem::read_unsigned(at + tangent + 3, 1);
    if (sign == 0x7F || sign == 0x81)
        return is_unit(at + tangent);
    return std::mem::read_unsigned(at + tangent, 4) == 0xFF000000;  // no tangent
};

fn are_vertices(u32 at, u32 stride, u32 tangent) {
    for (u32 i = 0, i < 4, i = i + 1) {
        if (!is_vertex(at + i * stride, stride, tangent))
            return false;
    }
    return true;
};

// The layout of the vertices at this place: 0 if there are none.
fn layout_at(u32 at) {
    if (at + 16 > std::mem::size() || std::mem::read_unsigned(at + 15, 1) != 0 || !is_unit(at + 12))
        return 0;
    if (are_vertices(at, 36, 32)) return 1;
    if (are_vertices(at, 44, 16)) return 2;
    if (are_vertices(at, 44, 40)) return 3;
    if (are_vertices(at, 60, 56)) return 4;
    if (are_vertices(at, 52, 16)) return 5;
    return 0;
};

// Steps are small next to what is behind, so as not to jump over an index buffer into the next vertices.
fn count_vertices(u32 at, u32 stride, u32 tangent) {
    u32 last = 3;
    u32 step = 4;
    while (is_vertex(at + (last + step) * stride, stride, tangent)) {
        last = last + step;
        step = last / 32;
        if (step < 4)
            step = 4;
    }
    u32 end = last + step;
    while (end - last > 1) {
        u32 middle = (last + end) / 2;
        if (is_vertex(at + middle * stride, stride, tangent))
            last = middle;
        else
            end = middle;
    }
    return last + 1;
};

// The size of a vertex, and where its tangent is, in each layout.
fn stride_of(u32 layout) {
    match (layout) {
        (1): return 36;
        (2 | 3): return 44;
        (4): return 60;
        (5): return 52;
    }
};

fn tangent_of(u32 layout) {
    match (layout) {
        (1): return 32;
        (2 | 5): return 16;
        (3): return 40;
        (4): return 56;
    }
};

// Looks for the next vertices here and there, in steps as above, and then goes back to the first of them.
fn indices_end(u32 at) {
    u32 place = at + 16;
    while (place < std::mem::size()) {
        for (u32 i = 0, i < 15, i = i + 1) {
            u32 vertex = place + 4 * i;
            u32 layout = layout_at(vertex);
            if (layout != 0) {
                u32 stride = stride_of(layout);
                u32 tangent = tangent_of(layout);
                while (vertex - stride > at && is_vertex(vertex - stride, stride, tangent))
                    vertex = vertex - stride;
                while (vertex % 16 != 0)
                    vertex = vertex + stride;
                return vertex;
            }
        }
        u32 step = (place - at) / 128 * 4;
        if (step < 64)
            step = 64;
        place = place + step;
    }
    return std::mem::size();
};

// Whole triangles, without the 0s that pad the buffer.
fn count_indices(u32 at, u32 end) {
    u32 size = (end - at) / 6 * 6;
    u32 used = end;
    while (used > at && end - used < 16 && std::mem::read_unsigned(used - 1, 1) == 0)
        used = used - 1;
    while (size >= 6 && at + size - 6 >= used && at + size - 6 > end - 16)
        size = size - 6;
    return size / 2;
};

struct Buffer {
    u32 start = $;
    u32 layout = layout_at(start);
    if (layout == 1)
        Vertex36 vertices[count_vertices(start, 36, 32)];
    else if (layout == 2)
        Vertex44 vertices[count_vertices(start, 44, 16)];
    else if (layout == 3)
        Vertex44Static vertices[count_vertices(start, 44, 40)];
    else if (layout == 4)
        Vertex60 vertices[count_vertices(start, 60, 56)];
    else if (layout == 5)
        Vertex52 vertices[count_vertices(start, 52, 16)];
    else {
        u32 end = indices_end(start);
        u16 indices[count_indices(start, end)];  // of the vertices before, from the segment's vertex_start
        $ = end;
    }
    $ = ($ + 15) / 16 * 16;
};

struct Arrays {            // cloth, bones, collision and others: only partly known
    if (header.size > 0x20)
        u8 data[header.size - 0x20];
    if (BONE_SIZE > 0)
        Bone bones[BONE_SIZE / 232] @ BONE_OFFSET;
};

Header header @ 0x00;
Arrays arrays @ 0x20;
Buffer buffers[while($ < std::mem::size())] @ (header.size + 15) / 16 * 16;
