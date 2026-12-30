// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct Item {
    metal::float2x2 small;
    metal::float3x3 m;
    float f;
    char _pad3[12];
};
struct type_5 {
    metal::float4x2 inner[2];
};
struct type_7 {
    metal::float4x4 inner[2];
};
struct type_8 {
    Item inner[2];
};
struct type_11 {
    uint inner[2];
};
struct type_12 {
    type_11 inner[3];
};
struct Payload {
    metal::float3x2 small;
    type_5 smalls;
    char _pad2[8];
    metal::float3x3 big;
    type_7 bigs;
    type_8 items;
    metal::packed_float3 v;
    type_12 flags;
    char _pad7[12];
};
struct VertexOutput {
    metal::float4 position;
};
struct type_14 {
    metal::float2x2 inner[3];
};

Payload load(
    object_data Payload const& p,
    uint i_6
) {
    Payload q = p;
    return q;
}

float pick(
    uint i_7,
    object_data Payload const& payload
) {
    float _e5 = payload.big[i_7][i_7];
    return _e5;
}

struct ts_mainInput {
};
[[max_total_threads_per_threadgroup(4)]] [[object]] void ts_main(
  metal::mesh_grid_properties nagaMeshGrid
, uint i [[thread_index_in_threadgroup]]
, metal::uint3 id [[threadgroup_position_in_grid]]
, object_data Payload& payload [[payload]]
) {
    if (i == 0u) {
        payload = {};
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    int j = static_cast<int>(id.x);
    payload.small = metal::float3x2 {};
    payload.small[1] = metal::float2(1.0);
    payload.small[i] = metal::float2(2.0);
    reinterpret_cast<object_data float*>(&payload.small[i])[j] = 3.0;
    reinterpret_cast<object_data float*>(&payload.small[i])[1] = 4.0;
    metal::float4x2 _e33 = payload.smalls.inner[1];
    payload.smalls.inner[i] = _e33;
    metal::float2 _e42 = payload.smalls.inner[i][j];
    payload.smalls.inner[i][1] = _e42;
    metal::float2 _e51 = payload.smalls.inner[i][2];
    payload.smalls.inner[i][j] = _e51;
    float _e62 = payload.smalls.inner[i][2][i];
    reinterpret_cast<object_data float*>(&payload.smalls.inner[i][j])[i] = _e62;
    metal::float3 _e69 = payload.big[i];
    payload.big[1] = _e69;
    metal::float3 _e76 = payload.big[1];
    payload.big[i] = _e76;
    float _e85 = payload.big[1][j];
    reinterpret_cast<object_data float*>(&payload.big[i])[i] = _e85;
    float _e94 = payload.big[j].z;
    reinterpret_cast<object_data float*>(&payload.big[1])[2] = _e94;
    metal::float4 _e103 = payload.bigs.inner[i][j];
    payload.bigs.inner[i][1] = _e103;
    reinterpret_cast<object_data float*>(&payload.bigs.inner[i][j])[i] = 5.0;
    reinterpret_cast<object_data float*>(&payload.bigs.inner[i][1])[j] = 6.0;
    reinterpret_cast<object_data float*>(&payload.bigs.inner[i][j])[2] = 7.0;
    reinterpret_cast<object_data float*>(&payload.items.inner[i].m[j])[i] = 8.0;
    metal::float2 _e139 = payload.items.inner[j].small[1];
    payload.items.inner[i].small[i] = _e139;
    metal::float3 _e150 = payload.items.inner[j].m[1];
    payload.items.inner[i].m[i] = _e150;
    Item _e157 = payload.items.inner[j];
    payload.items.inner[i] = _e157;
    type_5 s = payload.smalls;
    type_7 b = payload.bigs;
    metal::float2x2 t = payload.items.inner[i].small;
    payload.smalls = s;
    payload.bigs = b;
    metal::float3x2 _e177 = payload.small;
    payload.small = _e177 * t[0].x;
    float _e187 = payload.v[j];
    reinterpret_cast<object_data float*>(&payload.v)[i] = _e187;
    type_11 _e194 = payload.flags.inner[1];
    payload.flags.inner[i] = _e194;
    Payload _e196 = load(payload, i);
    payload.bigs = _e196.bigs;
    float _e203 = pick(i, payload);
    payload.v = _e196.v * _e203;
    if (i == 0u) {
        metal::uint3 grid = metal::uint3(1u, 1u, 1u);
        if (metal::any(grid > 256u) || grid.x > 1024u / metal::max(grid.y, 1u) / metal::max(grid.z, 1u)) {
            grid = metal::uint3(0u);
        }
        nagaMeshGrid.set_threadgroups_per_grid(grid);
    }
}


struct ms_mainInput {
};
struct ms_mainVertexOutput {
    metal::float4 position [[position]];
};
[[max_total_threads_per_threadgroup(4)]] [[mesh]] void ms_main(
  metal::mesh<ms_mainVertexOutput, void, 3, 1, metal::topology::triangle> meshOutput
, uint i_1 [[thread_index_in_threadgroup]]
, metal::uint3 id_1 [[threadgroup_position_in_grid]]
, object_data Payload const& payload [[payload]]
) {
    float x = {};
    uint zero_init_index = {};
    int j_1 = static_cast<int>(id_1.x);
    uint _e125 = metal::min(3u, 3u);
    uint _e126 = metal::min(1u, 1u);
    bool _e130 = (_e125 == 0u) || (_e126 == 0u);
    uint _e131 = _e130 ? 0u : _e125;
    uint _e132 = _e130 ? 0u : _e126;
    if (i_1 == 0u) {
        meshOutput.set_primitive_count(_e132);
    }
    if (i_1 < _e131) {
        const auto value = VertexOutput {};
        meshOutput.set_vertex(i_1, ms_mainVertexOutput { value.position });
    }
    if (i_1 < _e132) {
        const uint first_index = i_1 * 3u;
        const auto indices = metal::uint3 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    type_5 s_1 = payload.smalls;
    type_7 b_1 = payload.bigs;
    Payload _e13 = load(payload, i_1);
    float _e18 = payload.small[i_1][j_1];
    float _e23 = payload.small[i_1].x;
    float _e30 = payload.smalls.inner[i_1][j_1].y;
    x = (_e18 + _e23) + _e30;
    float _e33 = x;
    float _e38 = payload.big[i_1][i_1];
    float _e45 = payload.items.inner[i_1].small[i_1][i_1];
    float _e53 = payload.items.inner[j_1].m[1][i_1];
    x = _e33 + ((_e38 + _e45) + _e53);
    float _e56 = x;
    float _e60 = payload.v[i_1];
    float _e61 = pick(i_1, payload);
    x = _e56 + (((_e60 + _e61) + s_1.inner[1][i_1].x) + b_1.inner[i_1][1].x);
    float _e72 = x;
    x = _e72 + ((_e13.v[0] + _e13.items.inner[i_1].m[1].x) + _e13.smalls.inner[1][1].x);
    float _e87 = x;
    metal::float2x2 _e92 = payload.items.inner[i_1].small;
    metal::float2 _e96 = payload.small[2];
    float _e104 = payload.bigs.inner[j_1][i_1].x;
    float _e111 = payload.bigs.inner[j_1][0].x;
    x = _e87 + (((_e92 * _e96).x + _e104) + _e111);
    float _e114 = x;
    metal::float3x3 _e117 = payload.big;
    x = _e114 + metal::determinant(_e117);
    float _e120 = x;
    if (i_1 < _e131) {
        const auto value_1 = VertexOutput {metal::float4(_e120)};
        meshOutput.set_vertex(i_1, ms_mainVertexOutput { value_1.position });
    }
    return;
}


struct ts_arrayInput {
};
[[max_total_threads_per_threadgroup(4)]] [[object]] void ts_array(
  metal::mesh_grid_properties nagaMeshGrid_1
, uint i_2 [[thread_index_in_threadgroup]]
, object_data type_14& array_payload [[payload]]
) {
    if (i_2 == 0u) {
        array_payload = {};
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    metal::float2 _e7 = array_payload.inner[1][i_2];
    array_payload.inner[i_2][1] = _e7;
    type_14 q_1 = array_payload;
    array_payload = q_1;
    array_payload.inner[2] = q_1.inner[i_2];
    if (i_2 == 0u) {
        metal::uint3 grid_1 = metal::uint3(1u, 1u, 1u);
        if (metal::any(grid_1 > 256u) || grid_1.x > 1024u / metal::max(grid_1.y, 1u) / metal::max(grid_1.z, 1u)) {
            grid_1 = metal::uint3(0u);
        }
        nagaMeshGrid_1.set_threadgroups_per_grid(grid_1);
    }
}


struct ms_arrayInput {
};
struct ms_arrayVertexOutput {
    metal::float4 position [[position]];
};
[[max_total_threads_per_threadgroup(4)]] [[mesh]] void ms_array(
  metal::mesh<ms_arrayVertexOutput, void, 3, 1, metal::topology::triangle> meshOutput_1
, uint i_3 [[thread_index_in_threadgroup]]
, object_data type_14 const& array_payload [[payload]]
) {
    uint zero_init_index_1 = {};
    uint _e15 = metal::min(3u, 3u);
    uint _e16 = metal::min(1u, 1u);
    bool _e20 = (_e15 == 0u) || (_e16 == 0u);
    uint _e21 = _e20 ? 0u : _e15;
    uint _e22 = _e20 ? 0u : _e16;
    if (i_3 == 0u) {
        meshOutput_1.set_primitive_count(_e22);
    }
    if (i_3 < _e21) {
        const auto value_2 = VertexOutput {};
        meshOutput_1.set_vertex(i_3, ms_arrayVertexOutput { value_2.position });
    }
    if (i_3 < _e22) {
        const uint first_index_1 = i_3 * 3u;
        const auto indices_1 = metal::uint3 {};
        meshOutput_1.set_index(first_index_1 + 0u, static_cast<metal::uchar>(indices_1.x));
        meshOutput_1.set_index(first_index_1 + 1u, static_cast<metal::uchar>(indices_1.y));
        meshOutput_1.set_index(first_index_1 + 2u, static_cast<metal::uchar>(indices_1.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    type_14 q_2 = array_payload;
    metal::float2 _e8 = array_payload.inner[i_3][i_3];
    if (i_3 < _e21) {
        const auto value_3 = VertexOutput {metal::float4(_e8, q_2.inner[i_3][1])};
        meshOutput_1.set_vertex(i_3, ms_arrayVertexOutput { value_3.position });
    }
    return;
}


struct ts_matrixInput {
};
[[max_total_threads_per_threadgroup(4)]] [[object]] void ts_matrix(
  metal::mesh_grid_properties nagaMeshGrid_2
, uint i_4 [[thread_index_in_threadgroup]]
, object_data metal::float2x2& matrix_payload [[payload]]
) {
    if (i_4 == 0u) {
        matrix_payload = {};
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    metal::float2 _e5 = matrix_payload[1];
    matrix_payload[i_4] = _e5;
    metal::float2x2 _e8 = matrix_payload;
    matrix_payload = _e8 * 2.0;
    if (i_4 == 0u) {
        metal::uint3 grid_2 = metal::uint3(1u, 1u, 1u);
        if (metal::any(grid_2 > 256u) || grid_2.x > 1024u / metal::max(grid_2.y, 1u) / metal::max(grid_2.z, 1u)) {
            grid_2 = metal::uint3(0u);
        }
        nagaMeshGrid_2.set_threadgroups_per_grid(grid_2);
    }
}


struct ms_matrixInput {
};
struct ms_matrixVertexOutput {
    metal::float4 position [[position]];
};
[[max_total_threads_per_threadgroup(4)]] [[mesh]] void ms_matrix(
  metal::mesh<ms_matrixVertexOutput, void, 3, 1, metal::topology::triangle> meshOutput_2
, uint i_5 [[thread_index_in_threadgroup]]
, object_data metal::float2x2 const& matrix_payload [[payload]]
) {
    uint zero_init_index_2 = {};
    uint _e13 = metal::min(3u, 3u);
    uint _e14 = metal::min(1u, 1u);
    bool _e18 = (_e13 == 0u) || (_e14 == 0u);
    uint _e19 = _e18 ? 0u : _e13;
    uint _e20 = _e18 ? 0u : _e14;
    if (i_5 == 0u) {
        meshOutput_2.set_primitive_count(_e20);
    }
    if (i_5 < _e19) {
        const auto value_4 = VertexOutput {};
        meshOutput_2.set_vertex(i_5, ms_matrixVertexOutput { value_4.position });
    }
    if (i_5 < _e20) {
        const uint first_index_2 = i_5 * 3u;
        const auto indices_2 = metal::uint3 {};
        meshOutput_2.set_index(first_index_2 + 0u, static_cast<metal::uchar>(indices_2.x));
        meshOutput_2.set_index(first_index_2 + 1u, static_cast<metal::uchar>(indices_2.y));
        meshOutput_2.set_index(first_index_2 + 2u, static_cast<metal::uchar>(indices_2.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::float2 _e5 = matrix_payload[i_5];
    metal::float2 _e8 = matrix_payload[1];
    if (i_5 < _e19) {
        const auto value_5 = VertexOutput {metal::float4(_e5, _e8)};
        meshOutput_2.set_vertex(i_5, ms_matrixVertexOutput { value_5.position });
    }
    return;
}
