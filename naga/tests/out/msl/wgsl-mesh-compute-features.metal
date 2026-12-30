// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct _mslBufferSizes {
    uint size4;
};

struct type_1 {
    uint inner[4];
};
struct Payload {
    uint count;
    type_1 sums;
};
struct VertexOutput {
    metal::float4 position;
};
struct type_4 {
    metal::float4 inner[16];
};
typedef uint type_5[1];
uint naga_div(uint lhs, uint rhs) {
    return lhs / metal::select(rhs, 1u, rhs == 0u);
}


struct ts_mainInput {
};
[[max_total_threads_per_threadgroup(16)]] [[object]] void ts_main(
  metal::mesh_grid_properties nagaMeshGrid
, uint i [[thread_index_in_threadgroup]]
, uint subgroup_i [[thread_index_in_simdgroup]]
, object_data Payload& payload [[payload]]
, device type_5& values [[user(fake0)]]
, constant _mslBufferSizes& _buffer_sizes [[user(fake0)]]
) {
    threadgroup struct {
        metal::atomic_uint visible;
    } nagaWorkgroupMemory;
    threadgroup metal::atomic_uint& visible = nagaWorkgroupMemory.visible;
    if (i == 0u) {
        payload = {};
        metal::atomic_store_explicit(&visible, 0, metal::memory_order_relaxed);
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    uint _e4 = values[i];
    if (_e4 > 3u) {
        uint _e9 = metal::atomic_fetch_add_explicit(&visible, 1u, metal::memory_order_relaxed);
    }
    uint _e10 = metal::simd_sum(i);
    if (subgroup_i == 0u) {
        payload.sums.inner[naga_div(i, 4u)] = _e10;
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_device);
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    uint _e19 = metal::atomic_load_explicit(&visible, metal::memory_order_relaxed);
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    if (i == 0u) {
        payload.count = _e19;
        values[_e19] = _e10;
    }
    if (i == 0u) {
        metal::uint3 grid = metal::uint3(_e19, 1u, 1u);
        if (metal::any(grid > 256u) || grid.x > 1024u / metal::max(grid.y, 1u) / metal::max(grid.z, 1u)) {
            grid = metal::uint3(0u);
        }
        nagaMeshGrid.set_threadgroups_per_grid(grid);
    }
}

uint naga_mod(uint lhs, uint rhs) {
    return lhs % metal::select(rhs, 1u, rhs == 0u);
}


struct ms_mainInput {
};
struct ms_mainVertexOutput {
    metal::float4 position [[position]];
};
[[max_total_threads_per_threadgroup(16)]] [[mesh]] void ms_main(
  metal::mesh<ms_mainVertexOutput, void, 16, 8, metal::topology::triangle> meshOutput
, uint i_1 [[thread_index_in_threadgroup]]
, object_data Payload const& payload [[payload]]
, device metal::atomic_uint& total [[user(fake0)]]
, device type_5& values [[user(fake0)]]
, constant _mslBufferSizes& _buffer_sizes [[user(fake0)]]
) {
    threadgroup struct {
        type_4 positions;
    } nagaWorkgroupMemory_1;
    threadgroup type_4& positions = nagaWorkgroupMemory_1.positions;
    if (i_1 == 0u) {
        positions = {};
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    uint zero_init_index = {};
    uint _e9 = payload.sums.inner[naga_div(i_1, 4u)];
    positions.inner[i_1] = metal::float4(static_cast<float>(i_1), static_cast<float>(_e9), 0.0, 1.0);
    uint _e14 = metal::simd_max(i_1);
    uint _e16 = metal::atomic_fetch_max_explicit(&total, _e14, metal::memory_order_relaxed);
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    uint _e20 = payload.count;
    uint _e46 = metal::min(16u, 16u);
    uint _e47 = metal::min(_e20, 8u);
    bool _e51 = (_e46 == 0u) || (_e47 == 0u);
    uint _e52 = _e51 ? 0u : _e46;
    uint _e53 = _e51 ? 0u : _e47;
    if (i_1 == 0u) {
        meshOutput.set_primitive_count(_e53);
    }
    if (i_1 < _e52) {
        const auto value = VertexOutput {};
        meshOutput.set_vertex(i_1, ms_mainVertexOutput { value.position });
    }
    if (i_1 < _e53) {
        const uint first_index = i_1 * 3u;
        const auto indices = metal::uint3 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::float4 _e23 = positions.inner[i_1];
    metal::float4 _e30 = positions.inner[naga_mod(i_1 + 1u, 16u)];
    if (i_1 < _e52) {
        const auto value_1 = VertexOutput {_e23 + _e30};
        meshOutput.set_vertex(i_1, ms_mainVertexOutput { value_1.position });
    }
    uint _e35 = payload.count;
    if (i_1 < _e35) {
        if (i_1 < _e53) {
            const uint first_index_1 = i_1 * 3u;
            const auto indices_1 = metal::min(metal::uint3(i_1, i_1 + 1u, naga_mod(_e16, 16u)), metal::uint3(_e52 - 1u));
            meshOutput.set_index(first_index_1 + 0u, static_cast<metal::uchar>(indices_1.x));
            meshOutput.set_index(first_index_1 + 1u, static_cast<metal::uchar>(indices_1.y));
            meshOutput.set_index(first_index_1 + 2u, static_cast<metal::uchar>(indices_1.z));
        }
        values[i_1] = _e14;
        return;
    } else {
        return;
    }
}
