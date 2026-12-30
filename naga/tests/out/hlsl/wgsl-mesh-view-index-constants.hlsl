typedef struct { float2 _0; float2 _1; } __mat2x2_f32;
float2 __get_col_of_mat2x2_f32(__mat2x2_f32 mat, uint idx) {
    switch(idx) {
    case 0: { return mat._0; }
    case 1: { return mat._1; }
    default: { return (float2)0; }
    }
}
void __set_col_of_mat2x2_f32(__mat2x2_f32 mat, uint idx, float2 value) {
    switch(idx) {
    case 0: { mat._0 = value; break; }
    case 1: { mat._1 = value; break; }
    }
}
void __set_el_of_mat2x2_f32(__mat2x2_f32 mat, uint idx, uint vec_idx, float value) {
    switch(idx) {
    case 0: { mat._0[vec_idx] = value; break; }
    case 1: { mat._1[vec_idx] = value; break; }
    }
}

struct Uniforms {
    float4 v;
    row_major float4x4 m;
    __mat2x2_f32 narrows[2];
    row_major float3x3 m3s[2];
    int _pad4_0;
    float2 narrow_0; float2 narrow_1; float2 narrow_2;
    int _end_pad_0;
    int _end_pad_1;
};

struct Immediates {
    float4 v;
    row_major float3x3 m;
    int _pad2_0;
    float2 narrow_0; float2 narrow_1;
};

struct Item {
    float scale;
    int _pad1_0;
    int _pad1_1;
    int _pad1_2;
    float3 offset;
    int _pad2_0;
    float2 narrow_0; float2 narrow_1;
    row_major float3x3 m;
    int _pad4_0;
    float values[2];
    __mat2x2_f32 narrows[2];
    int _end_pad_0;
    int _end_pad_1;
};

struct VertexOutput {
    float4 position : SV_Position;
};

typedef float2 ret_Constructarray2_float2_[2];
ret_Constructarray2_float2_ Constructarray2_float2_(float2 arg0, float2 arg1) {
    float2 ret[2] = { arg0, arg1 };
    return ret;
}

typedef float2x2 ret_Constructarray2_float2x2_[2];
ret_Constructarray2_float2x2_ Constructarray2_float2x2_(float2x2 arg0, float2x2 arg1) {
    float2x2 ret[2] = { arg0, arg1 };
    return ret;
}

typedef float ret_Constructarray2_float_[2];
ret_Constructarray2_float_ Constructarray2_float_(float arg0, float arg1) {
    float ret[2] = { arg0, arg1 };
    return ret;
}

Item ConstructItem(float arg0, float3 arg1, float2x2 arg2, float3x3 arg3, float arg4[2], float2x2 arg5[2]) {
    Item ret = (Item)0;
    ret.scale = arg0;
    ret.offset = arg1;
    ret.narrow_0 = arg2[0];
    ret.narrow_1 = arg2[1];
    ret.m = arg3;
    ret.values = arg4;
    ret.narrows = (__mat2x2_f32[2])arg5;
    return ret;
}

typedef Item ret_Constructarray2_Item_[2];
ret_Constructarray2_Item_ Constructarray2_Item_(Item arg0, Item arg1) {
    Item ret[2] = { arg0, arg1 };
    return ret;
}

float2x2 ZeroValuefloat2x2() {
    return (float2x2)0;
}

float3x3 ZeroValuefloat3x3() {
    return (float3x3)0;
}

typedef float2x2 ret_ZeroValuearray2_float2x2_[2];
ret_ZeroValuearray2_float2x2_ ZeroValuearray2_float2x2_() {
    return (float2x2[2])0;
}

Item ZeroValueItem() {
    return (Item)0;
}

typedef int2 ret_ZeroValuearray3_int2_[3];
ret_ZeroValuearray3_int2_ ZeroValuearray3_int2_() {
    return (int2[3])0;
}

static const float2 TYPED[2] = { float2(1.0, 2.0), float2(3.0, 3.0) };
static const float2x2 MATRICES[2] = { { 1.0, 2.0, 3.0, 4.0 }, { 0.0, 0.0, 0.0, 0.0 } };
static const Item ITEMS[2] = { { 1.0, 0, 0, 0, float3(2.0, 2.0, 2.0), 0, 1.0, 2.0, 3.0, 4.0, { 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 }, 0, { 5.0, 6.0 }, { { 0.0, 0.0, 0.0, 0.0 }, { 0.0, 0.0, 0.0, 0.0 } }, 0, 0 }, { 0.0, 0, 0, 0, float3(0.0, 0.0, 0.0), 0, 0.0, 0.0, 0.0, 0.0, { 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 }, 0, { 0.0, 0.0 }, { { 0.0, 0.0, 0.0, 0.0 }, { 0.0, 0.0, 0.0, 0.0 } }, 0, 0 } };
static const uint3 VECTOR = uint3(1u, 2u, 3u);
static const int2 ZEROS[3] = { int2(int(0), int(0)), int2(int(0), int(0)), int2(int(0), int(0)) };

cbuffer uniforms : register(b0) { Uniforms uniforms; }
cbuffer narrow : register(b1) { __mat2x2_f32 narrow; }
ByteAddressBuffer stored : register(t2);
cbuffer immediates_block : register(b3) { uint4 immediates_raw[5]; };
static Immediates immediates;
Immediates ConstructImmediates(float4 arg0, float3x3 arg1, float2x2 arg2) {
    Immediates ret = (Immediates)0;
    ret.v = arg0;
    ret.m = arg1;
    ret.narrow_0 = arg2[0];
    ret.narrow_1 = arg2[1];
    return ret;
}


struct MeshVertexOutput_ms_main {
    float4 position : SV_Position;
};

float3x2 GetMatnarrowOnUniforms(Uniforms obj) {
    return float3x2(obj.narrow_0, obj.narrow_1, obj.narrow_2);
}

void SetMatnarrowOnUniforms(Uniforms obj, float3x2 mat) {
    obj.narrow_0 = mat[0];
    obj.narrow_1 = mat[1];
    obj.narrow_2 = mat[2];
}

void SetMatVecnarrowOnUniforms(Uniforms obj, float2 vec, uint mat_idx) {
    switch(mat_idx) {
    case 0: { obj.narrow_0 = vec; break; }
    case 1: { obj.narrow_1 = vec; break; }
    case 2: { obj.narrow_2 = vec; break; }
    }
}

void SetMatScalarnarrowOnUniforms(Uniforms obj, float scalar, uint mat_idx, uint vec_idx) {
    switch(mat_idx) {
    case 0: { obj.narrow_0[vec_idx] = scalar; break; }
    case 1: { obj.narrow_1[vec_idx] = scalar; break; }
    case 2: { obj.narrow_2[vec_idx] = scalar; break; }
    }
}

float2x2 GetMatnarrowOnImmediates(Immediates obj) {
    return float2x2(obj.narrow_0, obj.narrow_1);
}

void SetMatnarrowOnImmediates(Immediates obj, float2x2 mat) {
    obj.narrow_0 = mat[0];
    obj.narrow_1 = mat[1];
}

void SetMatVecnarrowOnImmediates(Immediates obj, float2 vec, uint mat_idx) {
    switch(mat_idx) {
    case 0: { obj.narrow_0 = vec; break; }
    case 1: { obj.narrow_1 = vec; break; }
    }
}

void SetMatScalarnarrowOnImmediates(Immediates obj, float scalar, uint mat_idx, uint vec_idx) {
    switch(mat_idx) {
    case 0: { obj.narrow_0[vec_idx] = scalar; break; }
    case 1: { obj.narrow_1[vec_idx] = scalar; break; }
    }
}

float naga_select_float4(float4 v, uint i) { return i == 0u ? v.x : i == 1u ? v.y : i == 2u ? v.z : v.w; }
float2 naga_select_float3x2(float3x2 v, uint i) { return i == 0u ? v[0] : i == 1u ? v[1] : v[2]; }
float naga_select_float2(float2 v, uint i) { return i == 0u ? v.x : v.y; }
float naga_select_float3(float3 v, uint i) { return i == 0u ? v.x : i == 1u ? v.y : v.z; }
float3 naga_select_float3x3(float3x3 v, uint i) { return i == 0u ? v[0] : i == 1u ? v[1] : v[2]; }
float2 naga_select_float2x2(float2x2 v, uint i) { return i == 0u ? v[0] : v[1]; }
float memory(uint view_1)
{
    uint next = (uint)0;
    float sum = (float)0;

    next = view_1;
    uint _e2 = next;
    if ((_e2 == 0u)) {
        next = 1u;
    }
    uint last = next;
    float _e10 = naga_select_float4(uniforms.v, uint(view_1));
    float _e16 = naga_select_float4(uniforms.v, uint((view_1 + 1u)));
    float _e21 = naga_select_float4(uniforms.v, uint(last));
    sum = ((_e10 + _e16) + _e21);
    float _e24 = sum;
    float _e29 = uniforms.m[view_1].x;
    float _e34 = naga_select_float4(uniforms.m[view_1], uint(view_1));
    float _e40 = naga_select_float4(uniforms.m[1], uint(last));
    sum = (_e24 + ((_e29 + _e34) + _e40));
    float _e43 = sum;
    float _e48 = naga_select_float3x2(float3x2(uniforms.narrow_0, uniforms.narrow_1, uniforms.narrow_2), uint(view_1)).y;
    float _e53 = naga_select_float2(naga_select_float3x2(float3x2(uniforms.narrow_0, uniforms.narrow_1, uniforms.narrow_2), uint(view_1)), uint(last));
    float _e59 = naga_select_float2(float3x2(uniforms.narrow_0, uniforms.narrow_1, uniforms.narrow_2)[1], uint(view_1));
    sum = (_e43 + ((_e48 + _e53) + _e59));
    float _e62 = sum;
    float _e68 = naga_select_float2(__get_col_of_mat2x2_f32(uniforms.narrows[view_1], view_1), uint(view_1));
    float _e74 = __get_col_of_mat2x2_f32(uniforms.narrows[1], view_1).x;
    sum = (_e62 + (_e68 + _e74));
    float _e77 = sum;
    float _e85 = naga_select_float3(uniforms.m3s[view_1][view_1], uint((view_1 + 1u)));
    sum = (_e77 + _e85);
    float _e87 = sum;
    float _e91 = __get_col_of_mat2x2_f32(narrow, view_1).x;
    float _e95 = naga_select_float2(__get_col_of_mat2x2_f32(narrow, view_1), uint(view_1));
    sum = (_e87 + (_e91 + _e95));
    float _e98 = sum;
    float _e102 = asfloat(stored.Load(view_1*4+0));
    float _e107 = asfloat(stored.Load(last*4+view_1*16+16));
    float _e113 = asfloat(stored.Load(view_1*4+last*8+208));
    sum = (_e98 + ((_e102 + _e107) + _e113));
    float _e116 = sum;
    float _e120 = naga_select_float4(immediates.v, uint(view_1));
    float _e126 = naga_select_float4(immediates.v, uint((view_1 + 1u)));
    float _e131 = naga_select_float4(immediates.v, uint(last));
    sum = (_e116 + ((_e120 + _e126) + _e131));
    float _e134 = sum;
    float _e139 = naga_select_float3x3(immediates.m, uint(view_1)).x;
    float _e144 = naga_select_float3(naga_select_float3x3(immediates.m, uint(view_1)), uint(last));
    float _e150 = naga_select_float3(immediates.m[2], uint(view_1));
    sum = (_e134 + ((_e139 + _e144) + _e150));
    float _e153 = sum;
    float _e158 = naga_select_float2x2(float2x2(immediates.narrow_0, immediates.narrow_1), uint(view_1)).x;
    float _e163 = naga_select_float2(naga_select_float2x2(float2x2(immediates.narrow_0, immediates.narrow_1), uint(last)), uint(view_1));
    sum = (_e153 + (_e158 + _e163));
    float _e166 = sum;
    return _e166;
}

typedef float ret_Constructarray3_float_[3];
ret_Constructarray3_float_ Constructarray3_float_(float arg0, float arg1, float arg2) {
    float ret[3] = { arg0, arg1, arg2 };
    return ret;
}

typedef float ret_Constructarray2_array2_float__[2][2];
ret_Constructarray2_array2_float__ Constructarray2_array2_float__(float arg0[2], float arg1[2]) {
    float ret[2][2] = { arg0, arg1 };
    return ret;
}

float2x2 GetMatnarrowOnItem(Item obj) {
    return float2x2(obj.narrow_0, obj.narrow_1);
}

void SetMatnarrowOnItem(Item obj, float2x2 mat) {
    obj.narrow_0 = mat[0];
    obj.narrow_1 = mat[1];
}

void SetMatVecnarrowOnItem(Item obj, float2 vec, uint mat_idx) {
    switch(mat_idx) {
    case 0: { obj.narrow_0 = vec; break; }
    case 1: { obj.narrow_1 = vec; break; }
    }
}

void SetMatScalarnarrowOnItem(Item obj, float scalar, uint mat_idx, uint vec_idx) {
    switch(mat_idx) {
    case 0: { obj.narrow_0[vec_idx] = scalar; break; }
    case 1: { obj.narrow_1[vec_idx] = scalar; break; }
    }
}

static const float constant[2] = { -0.5, 0.5 };
static const float constant_1[2] = { -0.5, 0.5 };
static const float2 constant_2[2] = { float2(5.0, 6.0), float2(7.0, 8.0) };
static const float2 constant_3[2] = { float2(5.0, 6.0), float2(7.0, 8.0) };
static const float constant_4[3] = { 5.0, 6.0, 7.0 };
static const float constant_5[3] = { 1.0, 2.0, 3.0 };
uint naga_select_uint3(uint3 v, uint i) { return i == 0u ? v.x : i == 1u ? v.y : v.z; }
static const float4x3 constant_6 = { 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0 };
static const float4x3 constant_7 = { 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0 };
static const float constant_8[2][2] = { { 1.0, 2.0 }, { 3.0, 4.0 } };
static const float constant_9[2][2] = { { 1.0, 2.0 }, { 3.0, 4.0 } };
static const float constant_10[2][2] = { { 1.0, 2.0 }, { 3.0, 4.0 } };
static const float constant_11[2][2] = { { 1.0, 2.0 }, { 3.0, 4.0 } };
float constants(uint i, uint view_2)
{
    float sum_1 = (float)0;

    sum_1 = (((constant[min(uint(view_2), 1u)] + constant_1[min(uint((view_2 + 1u)), 1u)]) + TYPED[min(uint(view_2), 1u)].x) + naga_select_float2(TYPED[min(uint(i), 1u)], uint(view_2)));
    float _e26 = sum_1;
    sum_1 = (_e26 + ((constant_2[min(uint(view_2), 1u)].y + naga_select_float2(constant_3[min(uint(i), 1u)], uint(view_2))) + constant_4[min(uint(view_2), 2u)]));
    float _e49 = sum_1;
    sum_1 = (_e49 + (constant_5[min(uint(view_2), 2u)] + naga_select_float2(float2(1.0, 2.0), uint(view_2))));
    float _e61 = sum_1;
    sum_1 = (_e61 + (float(naga_select_uint3(VECTOR, uint(view_2))) + float(ZEROS[min(uint(view_2), 2u)].x)));
    float _e71 = sum_1;
    sum_1 = (_e71 + ((constant_6[min(uint(view_2), 3u)].x + naga_select_float3(constant_7[min(uint(view_2), 3u)], uint(view_2))) + naga_select_float3(float3(4.0, 5.0, 6.0), uint(view_2))));
    float _e118 = sum_1;
    sum_1 = (_e118 + (constant_8[min(uint(i), 1u)][min(uint(view_2), 1u)] + constant_9[min(uint(view_2), 1u)][min(uint(view_2), 1u)]));
    float _e139 = sum_1;
    sum_1 = (_e139 + ((MATRICES[min(uint(i), 1u)][min(uint(view_2), 1u)].x + naga_select_float2(MATRICES[min(uint(i), 1u)][min(uint(view_2), 1u)], uint(view_2))) + naga_select_float2(MATRICES[min(uint(view_2), 1u)][1], uint(view_2))));
    float _e155 = sum_1;
    sum_1 = (_e155 + ((ITEMS[min(uint(view_2), 1u)].scale + naga_select_float3(ITEMS[min(uint(view_2), 1u)].offset, uint(view_2))) + ITEMS[min(uint(i), 1u)].values[min(uint(view_2), 1u)]));
    float _e170 = sum_1;
    sum_1 = (_e170 + ((naga_select_float2x2(float2x2(ITEMS[min(uint(view_2), 1u)].narrow_0, ITEMS[min(uint(view_2), 1u)].narrow_1), uint(view_2)).x + naga_select_float2(naga_select_float2x2(float2x2(ITEMS[min(uint(i), 1u)].narrow_0, ITEMS[min(uint(i), 1u)].narrow_1), uint(view_2)), uint(view_2))) + naga_select_float3(ITEMS[min(uint(i), 1u)].m[min(uint(view_2), 2u)], uint(view_2))));
    float _e189 = sum_1;
    sum_1 = (_e189 + (__get_col_of_mat2x2_f32(ITEMS[min(uint(i), 1u)].narrows[min(uint(view_2), 1u)], view_2).x + naga_select_float2(__get_col_of_mat2x2_f32(ITEMS[min(uint(view_2), 1u)].narrows[min(uint(i), 1u)], view_2), uint(view_2))));
    float2 vector_row = TYPED[min(uint(i), 1u)];
    float2 column = MATRICES[min(uint(i), 1u)][min(uint(view_2), 1u)];
    float _e227 = sum_1;
    sum_1 = (_e227 + (((constant_10[min(uint(i), 1u)][min(uint(view_2), 1u)] + naga_select_float2(vector_row, uint(view_2))) + naga_select_float2(MATRICES[min(uint(i), 1u)][min(uint(view_2), 1u)], uint(view_2))) + naga_select_float2(column, uint(view_2))));
    float _e237 = sum_1;
    sum_1 = (_e237 + (((ITEMS[min(uint(i), 1u)].values[min(uint(view_2), 1u)] + naga_select_float3(ITEMS[min(uint(i), 1u)].m[min(uint(view_2), 2u)], uint(view_2))) + constant_11[min(uint(i), 1u)][min(uint(view_2), 1u)]) + naga_select_float2(ITEMS[min(uint(i), 1u)].narrows[min(uint(view_2), 1u)]._1, uint(view_2))));
    float _e252 = sum_1;
    return _e252;
}

uint naga_mod(uint lhs, uint rhs) {
    return lhs % (rhs == 0u ? 1u : rhs);
}

VertexOutput ConstructVertexOutput(float4 arg0) {
    VertexOutput ret = (VertexOutput)0;
    ret.position = arg0;
    return ret;
}

VertexOutput ZeroValueVertexOutput() {
    return (VertexOutput)0;
}

uint3 ZeroValueuint3() {
    return (uint3)0;
}

[numthreads(3, 1, 1)]
[outputtopology("triangle")]
void ms_main(uint index : SV_GroupIndex, uint view : SV_ViewID, out indices uint3 triangleIndices[1], out vertices MeshVertexOutput_ms_main vertices_[3])
{
    immediates = ConstructImmediates(float4(asfloat(immediates_raw[0].x), asfloat(immediates_raw[0].y), asfloat(immediates_raw[0].z), asfloat(immediates_raw[0].w)), float3x3(float3(asfloat(immediates_raw[1].x), asfloat(immediates_raw[1].y), asfloat(immediates_raw[1].z)), float3(asfloat(immediates_raw[2].x), asfloat(immediates_raw[2].y), asfloat(immediates_raw[2].z)), float3(asfloat(immediates_raw[3].x), asfloat(immediates_raw[3].y), asfloat(immediates_raw[3].z))), float2x2(float2(asfloat(immediates_raw[4].x), asfloat(immediates_raw[4].y)), float2(asfloat(immediates_raw[4].z), asfloat(immediates_raw[4].w))));
    uint zero_init_index = (uint)0;

    uint _e24 = min(3u, 3u);
    uint _e25 = min(1u, 1u);
    bool _e29 = ((_e24 == 0u) || (_e25 == 0u));
    uint _e30 = (_e29 ? 0u : _e24);
    uint _e31 = (_e29 ? 0u : _e25);
    SetMeshOutputCounts(_e30, _e31);
    if (index == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_main)0; }
    if ((index < _e30)) {
        uint index_1 = index;
        const VertexOutput value = ZeroValueVertexOutput();
        vertices_[index_1].position = value.position;
    }
    if ((index < _e31)) {
        uint index_2 = index;
        triangleIndices[index_2] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    uint i_1 = naga_mod(index, 2u);
    const float _e6 = memory(view);
    const float _e7 = constants(i_1, view);
    if ((index < _e30)) {
        uint index_3 = index;
        const VertexOutput value_1 = ConstructVertexOutput(float4(_e6, _e7, ITEMS[min(uint(view), 1u)].m[min(uint(i_1), 2u)].xy));
        vertices_[index_3].position = value_1.position;
    }
    if ((index == 0u)) {
        if ((0u < _e31)) {
            uint index_4 = 0u;
            triangleIndices[index_4] = min(uint3(0u, 1u, 2u), ((_e30 - 1u)).xxx);
        }
        return;
    } else {
        return;
    }
}
