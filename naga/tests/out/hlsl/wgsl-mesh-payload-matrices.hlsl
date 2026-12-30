typedef struct { float2 _0; float2 _1; float2 _2; float2 _3; } __mat4x2_f32;
float2 __get_col_of_mat4x2_f32(__mat4x2_f32 mat, uint idx) {
    switch(idx) {
    case 0: { return mat._0; }
    case 1: { return mat._1; }
    case 2: { return mat._2; }
    case 3: { return mat._3; }
    default: { return (float2)0; }
    }
}
void __set_col_of_mat4x2_f32(__mat4x2_f32 mat, uint idx, float2 value) {
    switch(idx) {
    case 0: { mat._0 = value; break; }
    case 1: { mat._1 = value; break; }
    case 2: { mat._2 = value; break; }
    case 3: { mat._3 = value; break; }
    }
}
void __set_el_of_mat4x2_f32(__mat4x2_f32 mat, uint idx, uint vec_idx, float value) {
    switch(idx) {
    case 0: { mat._0[vec_idx] = value; break; }
    case 1: { mat._1[vec_idx] = value; break; }
    case 2: { mat._2[vec_idx] = value; break; }
    case 3: { mat._3[vec_idx] = value; break; }
    }
}

struct Item {
    float2 small_0; float2 small_1;
    row_major float3x3 m;
    int _pad2_0;
    float f;
    int _end_pad_0;
    int _end_pad_1;
    int _end_pad_2;
};

struct Payload {
    float2 small_0; float2 small_1; float2 small_2;
    __mat4x2_f32 smalls[2];
    int _pad2_0;
    int _pad2_1;
    row_major float3x3 big;
    int _pad3_0;
    row_major float4x4 bigs[2];
    Item items[2];
    float3 v;
    uint flags[3][2];
    int _end_pad_0;
    int _end_pad_1;
    int _end_pad_2;
};

struct VertexOutput {
    float4 position : SV_Position;
};

groupshared Payload payload_;
struct TaskPayload {
    float2x2 inner[3];
};
groupshared TaskPayload array_payload;
struct TaskPayload_1 {
    float2x2 inner;
};
groupshared TaskPayload_1 matrix_payload;

struct MeshVertexOutput_ms_main {
    float4 position : SV_Position;
};

struct MeshVertexOutput_ms_array {
    float4 position_1 : SV_Position;
};

struct MeshVertexOutput_ms_matrix {
    float4 position_2 : SV_Position;
};

float3x2 ZeroValuefloat3x2() {
    return (float3x2)0;
}

float3x2 GetMatsmallOnPayload(Payload obj) {
    return float3x2(obj.small_0, obj.small_1, obj.small_2);
}

void SetMatsmallOnPayload(Payload obj, float3x2 mat) {
    obj.small_0 = mat[0];
    obj.small_1 = mat[1];
    obj.small_2 = mat[2];
}

void SetMatVecsmallOnPayload(Payload obj, float2 vec, uint mat_idx) {
    switch(mat_idx) {
    case 0: { obj.small_0 = vec; break; }
    case 1: { obj.small_1 = vec; break; }
    case 2: { obj.small_2 = vec; break; }
    }
}

void SetMatScalarsmallOnPayload(Payload obj, float scalar, uint mat_idx, uint vec_idx) {
    switch(mat_idx) {
    case 0: { obj.small_0[vec_idx] = scalar; break; }
    case 1: { obj.small_1[vec_idx] = scalar; break; }
    case 2: { obj.small_2[vec_idx] = scalar; break; }
    }
}

float2x2 GetMatsmallOnItem(Item obj) {
    return float2x2(obj.small_0, obj.small_1);
}

void SetMatsmallOnItem(Item obj, float2x2 mat) {
    obj.small_0 = mat[0];
    obj.small_1 = mat[1];
}

void SetMatVecsmallOnItem(Item obj, float2 vec, uint mat_idx) {
    switch(mat_idx) {
    case 0: { obj.small_0 = vec; break; }
    case 1: { obj.small_1 = vec; break; }
    }
}

void SetMatScalarsmallOnItem(Item obj, float scalar, uint mat_idx, uint vec_idx) {
    switch(mat_idx) {
    case 0: { obj.small_0[vec_idx] = scalar; break; }
    case 1: { obj.small_1[vec_idx] = scalar; break; }
    }
}

[numthreads(4, 1, 1)]
void ts_main(uint i : SV_GroupIndex, uint3 id : SV_GroupID)
{
    if (i == 0) {
        payload_.small_0 = (float2)0;
    }
    if (i == 0) {
        payload_.small_1 = (float2)0;
    }
    if (i == 0) {
        payload_.small_2 = (float2)0;
    }
    [loop]
    for (uint zero_flat_index = i; zero_flat_index < 2u; zero_flat_index += 4u) {
        uint zero_index = zero_flat_index;
        payload_.smalls[zero_index] = (__mat4x2_f32)0;
    }
    if (i == 0) {
        payload_.big = (float3x3)0;
    }
    [loop]
    for (uint zero_flat_index_1 = i; zero_flat_index_1 < 2u; zero_flat_index_1 += 4u) {
        uint zero_index_1 = zero_flat_index_1;
        payload_.bigs[zero_index_1] = (float4x4)0;
    }
    [loop]
    for (uint zero_flat_index_2 = i; zero_flat_index_2 < 2u; zero_flat_index_2 += 4u) {
        uint zero_index_2 = zero_flat_index_2;
        payload_.items[zero_index_2].small_0 = (float2)0;
    }
    [loop]
    for (uint zero_flat_index_3 = i; zero_flat_index_3 < 2u; zero_flat_index_3 += 4u) {
        uint zero_index_2 = zero_flat_index_3;
        payload_.items[zero_index_2].small_1 = (float2)0;
    }
    [loop]
    for (uint zero_flat_index_4 = i; zero_flat_index_4 < 2u; zero_flat_index_4 += 4u) {
        uint zero_index_2 = zero_flat_index_4;
        payload_.items[zero_index_2].m = (float3x3)0;
    }
    [loop]
    for (uint zero_flat_index_5 = i; zero_flat_index_5 < 2u; zero_flat_index_5 += 4u) {
        uint zero_index_2 = zero_flat_index_5;
        payload_.items[zero_index_2].f = (float)0;
    }
    if (i == 0) {
        payload_.v = (float3)0;
    }
    [loop]
    for (uint zero_flat_index_6 = i; zero_flat_index_6 < 6u; zero_flat_index_6 += 4u) {
        uint zero_index_3 = zero_flat_index_6 / 2u;
        uint zero_index_4 = zero_flat_index_6 % 2u;
        payload_.flags[zero_index_3][zero_index_4] = (uint)0;
    }
    GroupMemoryBarrierWithGroupSync();
    uint i_1 = (uint)0;
    Payload local = (Payload)0;
    uint i_2 = (uint)0;
    float local_1 = (float)0;

    int j = int(id.x);
    const float3x2 value = ZeroValuefloat3x2();
    payload_.small_0 = value[0];
    payload_.small_1 = value[1];
    payload_.small_2 = value[2];
    payload_.small_1 = (1.0).xx;
    const uint column = min(uint(i), 2u);
    const float2 value_1 = (2.0).xx;
    if (column == 0u) { payload_.small_0 = value_1; } else if (column == 1u) { payload_.small_1 = value_1; } else { payload_.small_2 = value_1; }
    const uint column_1 = min(uint(i), 2u);
    const float value_2 = 3.0;
    if (column_1 == 0u) { payload_.small_0[min(uint(j), 1u)] = value_2; } else if (column_1 == 1u) { payload_.small_1[min(uint(j), 1u)] = value_2; } else { payload_.small_2[min(uint(j), 1u)] = value_2; }
    const uint column_2 = min(uint(i), 2u);
    const float value_3 = 4.0;
    if (column_2 == 0u) { payload_.small_0.y = value_3; } else if (column_2 == 1u) { payload_.small_1.y = value_3; } else { payload_.small_2.y = value_3; }
    float4x2 _e30 = float4x2(payload_.smalls[1]._0, payload_.smalls[1]._1, payload_.smalls[1]._2, payload_.smalls[1]._3);
    payload_.smalls[min(uint(i), 1u)]._0 = _e30[0];
    payload_.smalls[min(uint(i), 1u)]._1 = _e30[1];
    payload_.smalls[min(uint(i), 1u)]._2 = _e30[2];
    payload_.smalls[min(uint(i), 1u)]._3 = _e30[3];
    float2 _e39 = (uint(j) == 0u ? payload_.smalls[min(uint(i), 1u)]._0 : uint(j) == 1u ? payload_.smalls[min(uint(i), 1u)]._1 : uint(j) == 2u ? payload_.smalls[min(uint(i), 1u)]._2 : payload_.smalls[min(uint(i), 1u)]._3);
    payload_.smalls[min(uint(i), 1u)]._1 = _e39;
    float2 _e48 = payload_.smalls[min(uint(i), 1u)]._2;
    const uint column_3 = min(uint(j), 3u);
    if (column_3 == 0u) { payload_.smalls[min(uint(i), 1u)]._0 = _e48; } else if (column_3 == 1u) { payload_.smalls[min(uint(i), 1u)]._1 = _e48; } else if (column_3 == 2u) { payload_.smalls[min(uint(i), 1u)]._2 = _e48; } else { payload_.smalls[min(uint(i), 1u)]._3 = _e48; }
    float _e59 = payload_.smalls[min(uint(i), 1u)]._2[min(uint(i), 1u)];
    const uint column_4 = min(uint(j), 3u);
    if (column_4 == 0u) { payload_.smalls[min(uint(i), 1u)]._0[min(uint(i), 1u)] = _e59; } else if (column_4 == 1u) { payload_.smalls[min(uint(i), 1u)]._1[min(uint(i), 1u)] = _e59; } else if (column_4 == 2u) { payload_.smalls[min(uint(i), 1u)]._2[min(uint(i), 1u)] = _e59; } else { payload_.smalls[min(uint(i), 1u)]._3[min(uint(i), 1u)] = _e59; }
    float3 _e66 = (uint(i) == 0u ? payload_.big._m00_m01_m02 : uint(i) == 1u ? payload_.big._m10_m11_m12 : payload_.big._m20_m21_m22);
    payload_.big._m10_m11_m12 = _e66;
    float3 _e73 = payload_.big._m10_m11_m12;
    const uint column_5 = min(uint(i), 2u);
    if (column_5 == 0u) { payload_.big._m00_m01_m02 = _e73; } else if (column_5 == 1u) { payload_.big._m10_m11_m12 = _e73; } else { payload_.big._m20_m21_m22 = _e73; }
    float _e82 = payload_.big._m10_m11_m12[min(uint(j), 2u)];
    const uint column_6 = min(uint(i), 2u);
    const uint row = min(uint(i), 2u);
    if (column_6 == 0u) { if (row == 0u) { payload_.big._m00_m01_m02.x = _e82; } else if (row == 1u) { payload_.big._m00_m01_m02.y = _e82; } else { payload_.big._m00_m01_m02.z = _e82; } } else if (column_6 == 1u) { if (row == 0u) { payload_.big._m10_m11_m12.x = _e82; } else if (row == 1u) { payload_.big._m10_m11_m12.y = _e82; } else { payload_.big._m10_m11_m12.z = _e82; } } else { if (row == 0u) { payload_.big._m20_m21_m22.x = _e82; } else if (row == 1u) { payload_.big._m20_m21_m22.y = _e82; } else { payload_.big._m20_m21_m22.z = _e82; } }
    float _e91 = (uint(j) == 0u ? payload_.big._m00_m01_m02.z : uint(j) == 1u ? payload_.big._m10_m11_m12.z : payload_.big._m20_m21_m22.z);
    payload_.big._m10_m11_m12.z = _e91;
    float4 _e100 = (uint(j) == 0u ? payload_.bigs[min(uint(i), 1u)]._m00_m01_m02_m03 : uint(j) == 1u ? payload_.bigs[min(uint(i), 1u)]._m10_m11_m12_m13 : uint(j) == 2u ? payload_.bigs[min(uint(i), 1u)]._m20_m21_m22_m23 : payload_.bigs[min(uint(i), 1u)]._m30_m31_m32_m33);
    payload_.bigs[min(uint(i), 1u)]._m10_m11_m12_m13 = _e100;
    const uint column_7 = min(uint(j), 3u);
    const uint row_1 = min(uint(i), 3u);
    const float value_4 = 5.0;
    if (column_7 == 0u) { if (row_1 == 0u) { payload_.bigs[min(uint(i), 1u)]._m00_m01_m02_m03.x = value_4; } else if (row_1 == 1u) { payload_.bigs[min(uint(i), 1u)]._m00_m01_m02_m03.y = value_4; } else if (row_1 == 2u) { payload_.bigs[min(uint(i), 1u)]._m00_m01_m02_m03.z = value_4; } else { payload_.bigs[min(uint(i), 1u)]._m00_m01_m02_m03.w = value_4; } } else if (column_7 == 1u) { if (row_1 == 0u) { payload_.bigs[min(uint(i), 1u)]._m10_m11_m12_m13.x = value_4; } else if (row_1 == 1u) { payload_.bigs[min(uint(i), 1u)]._m10_m11_m12_m13.y = value_4; } else if (row_1 == 2u) { payload_.bigs[min(uint(i), 1u)]._m10_m11_m12_m13.z = value_4; } else { payload_.bigs[min(uint(i), 1u)]._m10_m11_m12_m13.w = value_4; } } else if (column_7 == 2u) { if (row_1 == 0u) { payload_.bigs[min(uint(i), 1u)]._m20_m21_m22_m23.x = value_4; } else if (row_1 == 1u) { payload_.bigs[min(uint(i), 1u)]._m20_m21_m22_m23.y = value_4; } else if (row_1 == 2u) { payload_.bigs[min(uint(i), 1u)]._m20_m21_m22_m23.z = value_4; } else { payload_.bigs[min(uint(i), 1u)]._m20_m21_m22_m23.w = value_4; } } else { if (row_1 == 0u) { payload_.bigs[min(uint(i), 1u)]._m30_m31_m32_m33.x = value_4; } else if (row_1 == 1u) { payload_.bigs[min(uint(i), 1u)]._m30_m31_m32_m33.y = value_4; } else if (row_1 == 2u) { payload_.bigs[min(uint(i), 1u)]._m30_m31_m32_m33.z = value_4; } else { payload_.bigs[min(uint(i), 1u)]._m30_m31_m32_m33.w = value_4; } }
    const uint row_2 = min(uint(j), 3u);
    const float value_5 = 6.0;
    if (row_2 == 0u) { payload_.bigs[min(uint(i), 1u)]._m10_m11_m12_m13.x = value_5; } else if (row_2 == 1u) { payload_.bigs[min(uint(i), 1u)]._m10_m11_m12_m13.y = value_5; } else if (row_2 == 2u) { payload_.bigs[min(uint(i), 1u)]._m10_m11_m12_m13.z = value_5; } else { payload_.bigs[min(uint(i), 1u)]._m10_m11_m12_m13.w = value_5; }
    const uint column_8 = min(uint(j), 3u);
    const float value_6 = 7.0;
    if (column_8 == 0u) { payload_.bigs[min(uint(i), 1u)]._m00_m01_m02_m03.z = value_6; } else if (column_8 == 1u) { payload_.bigs[min(uint(i), 1u)]._m10_m11_m12_m13.z = value_6; } else if (column_8 == 2u) { payload_.bigs[min(uint(i), 1u)]._m20_m21_m22_m23.z = value_6; } else { payload_.bigs[min(uint(i), 1u)]._m30_m31_m32_m33.z = value_6; }
    const uint column_9 = min(uint(j), 2u);
    const uint row_3 = min(uint(i), 2u);
    const float value_7 = 8.0;
    if (column_9 == 0u) { if (row_3 == 0u) { payload_.items[min(uint(i), 1u)].m._m00_m01_m02.x = value_7; } else if (row_3 == 1u) { payload_.items[min(uint(i), 1u)].m._m00_m01_m02.y = value_7; } else { payload_.items[min(uint(i), 1u)].m._m00_m01_m02.z = value_7; } } else if (column_9 == 1u) { if (row_3 == 0u) { payload_.items[min(uint(i), 1u)].m._m10_m11_m12.x = value_7; } else if (row_3 == 1u) { payload_.items[min(uint(i), 1u)].m._m10_m11_m12.y = value_7; } else { payload_.items[min(uint(i), 1u)].m._m10_m11_m12.z = value_7; } } else { if (row_3 == 0u) { payload_.items[min(uint(i), 1u)].m._m20_m21_m22.x = value_7; } else if (row_3 == 1u) { payload_.items[min(uint(i), 1u)].m._m20_m21_m22.y = value_7; } else { payload_.items[min(uint(i), 1u)].m._m20_m21_m22.z = value_7; } }
    float2 _e132 = payload_.items[min(uint(j), 1u)].small_1;
    const uint column_10 = min(uint(i), 1u);
    if (column_10 == 0u) { payload_.items[min(uint(i), 1u)].small_0 = _e132; } else { payload_.items[min(uint(i), 1u)].small_1 = _e132; }
    float3 _e143 = payload_.items[min(uint(j), 1u)].m._m10_m11_m12;
    const uint column_11 = min(uint(i), 2u);
    if (column_11 == 0u) { payload_.items[min(uint(i), 1u)].m._m00_m01_m02 = _e143; } else if (column_11 == 1u) { payload_.items[min(uint(i), 1u)].m._m10_m11_m12 = _e143; } else { payload_.items[min(uint(i), 1u)].m._m20_m21_m22 = _e143; }
    Item _e150;
    _e150.small_0 = payload_.items[min(uint(j), 1u)].small_0;
    _e150.small_1 = payload_.items[min(uint(j), 1u)].small_1;
    _e150.m = payload_.items[min(uint(j), 1u)].m;
    _e150.f = payload_.items[min(uint(j), 1u)].f;
    payload_.items[min(uint(i), 1u)].small_0 = _e150.small_0;
    payload_.items[min(uint(i), 1u)].small_1 = _e150.small_1;
    payload_.items[min(uint(i), 1u)].m = _e150.m;
    payload_.items[min(uint(i), 1u)].f = _e150.f;
    float4x2 s[2];
    for (uint i_10 = 0u; i_10 < 2u; i_10++) {
        s[i_10][0] = payload_.smalls[i_10]._0;
        s[i_10][1] = payload_.smalls[i_10]._1;
        s[i_10][2] = payload_.smalls[i_10]._2;
        s[i_10][3] = payload_.smalls[i_10]._3;
    }
    float4x4 b[2];
    for (uint i_11 = 0u; i_11 < 2u; i_11++) {
        b[i_11] = payload_.bigs[i_11];
    }
    float2x2 t = float2x2(payload_.items[min(uint(i), 1u)].small_0, payload_.items[min(uint(i), 1u)].small_1);
    for (uint i_12 = 0u; i_12 < 2u; i_12++) {
        payload_.smalls[i_12]._0 = s[i_12][0];
        payload_.smalls[i_12]._1 = s[i_12][1];
        payload_.smalls[i_12]._2 = s[i_12][2];
        payload_.smalls[i_12]._3 = s[i_12][3];
    }
    for (uint i_13 = 0u; i_13 < 2u; i_13++) {
        payload_.bigs[i_13] = b[i_13];
    }
    float3x2 _e170 = float3x2(payload_.small_0, payload_.small_1, payload_.small_2);
    const float3x2 value_8 = mul(t[0].x, _e170);
    payload_.small_0 = value_8[0];
    payload_.small_1 = value_8[1];
    payload_.small_2 = value_8[2];
    float _e180 = payload_.v[min(uint(j), 2u)];
    payload_.v[min(uint(i), 2u)] = _e180;
    uint _e187[2];
    for (uint i_14 = 0u; i_14 < 2u; i_14++) {
        _e187[i_14] = payload_.flags[1][i_14];
    }
    for (uint i_15 = 0u; i_15 < 2u; i_15++) {
        payload_.flags[min(uint(i), 2u)][i_15] = _e187[i_15];
    }
    i_1 = i;
    Payload _e189;
    _e189.small_0 = payload_.small_0;
    _e189.small_1 = payload_.small_1;
    _e189.small_2 = payload_.small_2;
    for (uint i_16 = 0u; i_16 < 2u; i_16++) {
        _e189.smalls[i_16]._0 = payload_.smalls[i_16]._0;
        _e189.smalls[i_16]._1 = payload_.smalls[i_16]._1;
        _e189.smalls[i_16]._2 = payload_.smalls[i_16]._2;
        _e189.smalls[i_16]._3 = payload_.smalls[i_16]._3;
    }
    _e189.big = payload_.big;
    for (uint i_17 = 0u; i_17 < 2u; i_17++) {
        _e189.bigs[i_17] = payload_.bigs[i_17];
    }
    for (uint i_18 = 0u; i_18 < 2u; i_18++) {
        _e189.items[i_18].small_0 = payload_.items[i_18].small_0;
        _e189.items[i_18].small_1 = payload_.items[i_18].small_1;
        _e189.items[i_18].m = payload_.items[i_18].m;
        _e189.items[i_18].f = payload_.items[i_18].f;
    }
    _e189.v = payload_.v;
    for (uint i_19 = 0u; i_19 < 3u; i_19++) {
        for (uint i_20 = 0u; i_20 < 2u; i_20++) {
            _e189.flags[i_19][i_20] = payload_.flags[i_19][i_20];
        }
    }
    local = _e189;
    Payload whole = local;
    const row_major float4x4 value_9[2] = whole.bigs;
    for (uint i_21 = 0u; i_21 < 2u; i_21++) {
        payload_.bigs[i_21] = value_9[i_21];
    }
    i_2 = i;
    uint _e199 = i_2;
    float _e204 = (uint(_e199) == 0u ? payload_.big._m00_m01_m02[min(uint(_e199), 2u)] : uint(_e199) == 1u ? payload_.big._m10_m11_m12[min(uint(_e199), 2u)] : payload_.big._m20_m21_m22[min(uint(_e199), 2u)]);
    local_1 = _e204;
    float _e206 = local_1;
    payload_.v = (whole.v * _e206);
    uint3 grid = uint3(1u, 1u, 1u);
    if (any(grid > 256u) || grid.x > 1024u / max(grid.y, 1u) / max(grid.z, 1u)) {
        grid = uint3(0u, 0u, 0u);
    }
    DispatchMesh(grid.x, grid.y, grid.z, payload_);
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

[numthreads(4, 1, 1)]
[outputtopology("triangle")]
void ms_main(uint i_3 : SV_GroupIndex, uint3 id_1 : SV_GroupID, out indices uint3 triangleIndices[1], out vertices MeshVertexOutput_ms_main vertices_[3], in payload Payload payload_1)
{
    float x = (float)0;
    uint i_4 = (uint)0;
    Payload local_2 = (Payload)0;
    uint i_5 = (uint)0;
    float local_3 = (float)0;
    uint zero_init_index = (uint)0;

    int j_1 = int(id_1.x);
    uint _e7 = min(3u, 3u);
    uint _e8 = min(1u, 1u);
    bool _e12 = ((_e7 == 0u) || (_e8 == 0u));
    uint _e13 = (_e12 ? 0u : _e7);
    uint _e14 = (_e12 ? 0u : _e8);
    SetMeshOutputCounts(_e13, _e14);
    if (i_3 == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_main)0; }
    if ((i_3 < _e13)) {
        uint index = i_3;
        const VertexOutput value_10 = ZeroValueVertexOutput();
        vertices_[index].position = value_10.position;
    }
    if ((i_3 < _e14)) {
        uint index_1 = i_3;
        triangleIndices[index_1] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    float4x2 s_1[2];
    for (uint i_22 = 0u; i_22 < 2u; i_22++) {
        s_1[i_22][0] = payload_1.smalls[i_22]._0;
        s_1[i_22][1] = payload_1.smalls[i_22]._1;
        s_1[i_22][2] = payload_1.smalls[i_22]._2;
        s_1[i_22][3] = payload_1.smalls[i_22]._3;
    }
    float4x4 b_1[2];
    for (uint i_23 = 0u; i_23 < 2u; i_23++) {
        b_1[i_23] = payload_1.bigs[i_23];
    }
    i_4 = i_3;
    Payload _e25;
    _e25.small_0 = payload_1.small_0;
    _e25.small_1 = payload_1.small_1;
    _e25.small_2 = payload_1.small_2;
    for (uint i_24 = 0u; i_24 < 2u; i_24++) {
        _e25.smalls[i_24]._0 = payload_1.smalls[i_24]._0;
        _e25.smalls[i_24]._1 = payload_1.smalls[i_24]._1;
        _e25.smalls[i_24]._2 = payload_1.smalls[i_24]._2;
        _e25.smalls[i_24]._3 = payload_1.smalls[i_24]._3;
    }
    _e25.big = payload_1.big;
    for (uint i_25 = 0u; i_25 < 2u; i_25++) {
        _e25.bigs[i_25] = payload_1.bigs[i_25];
    }
    for (uint i_26 = 0u; i_26 < 2u; i_26++) {
        _e25.items[i_26].small_0 = payload_1.items[i_26].small_0;
        _e25.items[i_26].small_1 = payload_1.items[i_26].small_1;
        _e25.items[i_26].m = payload_1.items[i_26].m;
        _e25.items[i_26].f = payload_1.items[i_26].f;
    }
    _e25.v = payload_1.v;
    for (uint i_27 = 0u; i_27 < 3u; i_27++) {
        for (uint i_28 = 0u; i_28 < 2u; i_28++) {
            _e25.flags[i_27][i_28] = payload_1.flags[i_27][i_28];
        }
    }
    local_2 = _e25;
    Payload w = local_2;
    float _e33 = (uint(i_3) == 0u ? payload_1.small_0[min(uint(j_1), 1u)] : uint(i_3) == 1u ? payload_1.small_1[min(uint(j_1), 1u)] : payload_1.small_2[min(uint(j_1), 1u)]);
    float _e38 = (uint(i_3) == 0u ? payload_1.small_0.x : uint(i_3) == 1u ? payload_1.small_1.x : payload_1.small_2.x);
    float _e45 = (uint(j_1) == 0u ? payload_1.smalls[min(uint(i_3), 1u)]._0.y : uint(j_1) == 1u ? payload_1.smalls[min(uint(i_3), 1u)]._1.y : uint(j_1) == 2u ? payload_1.smalls[min(uint(i_3), 1u)]._2.y : payload_1.smalls[min(uint(i_3), 1u)]._3.y);
    x = ((_e33 + _e38) + _e45);
    float _e48 = x;
    float _e53 = (uint(i_3) == 0u ? payload_1.big._m00_m01_m02[min(uint(i_3), 2u)] : uint(i_3) == 1u ? payload_1.big._m10_m11_m12[min(uint(i_3), 2u)] : payload_1.big._m20_m21_m22[min(uint(i_3), 2u)]);
    float _e60 = (uint(i_3) == 0u ? payload_1.items[min(uint(i_3), 1u)].small_0[min(uint(i_3), 1u)] : payload_1.items[min(uint(i_3), 1u)].small_1[min(uint(i_3), 1u)]);
    float _e68 = payload_1.items[min(uint(j_1), 1u)].m._m10_m11_m12[min(uint(i_3), 2u)];
    x = (_e48 + ((_e53 + _e60) + _e68));
    float _e71 = x;
    float _e75 = payload_1.v[min(uint(i_3), 2u)];
    i_5 = i_3;
    uint _e77 = i_5;
    float _e82 = (uint(_e77) == 0u ? payload_1.big._m00_m01_m02[min(uint(_e77), 2u)] : uint(_e77) == 1u ? payload_1.big._m10_m11_m12[min(uint(_e77), 2u)] : payload_1.big._m20_m21_m22[min(uint(_e77), 2u)]);
    local_3 = _e82;
    float _e84 = local_3;
    x = (_e71 + (((_e75 + _e84) + s_1[1][min(uint(i_3), 3u)].x) + b_1[min(uint(i_3), 1u)][1].x));
    float _e95 = x;
    x = (_e95 + ((w.v.x + w.items[min(uint(i_3), 1u)].m[1].x) + w.smalls[1]._1.x));
    float _e110 = x;
    float2x2 _e115 = float2x2(payload_1.items[min(uint(i_3), 1u)].small_0, payload_1.items[min(uint(i_3), 1u)].small_1);
    float2 _e119 = payload_1.small_2;
    float _e127 = (uint(i_3) == 0u ? payload_1.bigs[min(uint(j_1), 1u)]._m00_m01_m02_m03.x : uint(i_3) == 1u ? payload_1.bigs[min(uint(j_1), 1u)]._m10_m11_m12_m13.x : uint(i_3) == 2u ? payload_1.bigs[min(uint(j_1), 1u)]._m20_m21_m22_m23.x : payload_1.bigs[min(uint(j_1), 1u)]._m30_m31_m32_m33.x);
    float _e134 = payload_1.bigs[min(uint(j_1), 1u)]._m00_m01_m02_m03.x;
    x = (_e110 + ((mul(_e119, _e115).x + _e127) + _e134));
    float _e137 = x;
    float3x3 _e140 = payload_1.big;
    x = (_e137 + determinant(_e140));
    float _e143 = x;
    if ((i_3 < _e13)) {
        uint index_2 = i_3;
        const VertexOutput value_11 = ConstructVertexOutput((_e143).xxxx);
        vertices_[index_2].position = value_11.position;
    }
    return;
}

[numthreads(4, 1, 1)]
void ts_array(uint i_6 : SV_GroupIndex)
{
    [loop]
    for (uint zero_flat_index_7 = i_6; zero_flat_index_7 < 3u; zero_flat_index_7 += 4u) {
        uint zero_index_5 = zero_flat_index_7;
        array_payload.inner[zero_index_5] = (float2x2)0;
    }
    GroupMemoryBarrierWithGroupSync();
    float2 _e7 = (uint(i_6) == 0u ? array_payload.inner[1]._m00_m01 : array_payload.inner[1]._m10_m11);
    array_payload.inner[min(uint(i_6), 2u)]._m10_m11 = _e7;
    float2x2 q[3];
    for (uint i_29 = 0u; i_29 < 3u; i_29++) {
        q[i_29] = array_payload.inner[i_29];
    }
    for (uint i_30 = 0u; i_30 < 3u; i_30++) {
        array_payload.inner[i_30] = q[i_30];
    }
    array_payload.inner[2] = q[min(uint(i_6), 2u)];
    uint3 grid_1 = uint3(1u, 1u, 1u);
    if (any(grid_1 > 256u) || grid_1.x > 1024u / max(grid_1.y, 1u) / max(grid_1.z, 1u)) {
        grid_1 = uint3(0u, 0u, 0u);
    }
    DispatchMesh(grid_1.x, grid_1.y, grid_1.z, array_payload);
}

[numthreads(4, 1, 1)]
[outputtopology("triangle")]
void ms_array(uint i_7 : SV_GroupIndex, out indices uint3 triangleIndices_1[1], out vertices MeshVertexOutput_ms_array vertices_1[3], in payload TaskPayload array_payload_1)
{
    uint zero_init_index_1 = (uint)0;

    uint _e15 = min(3u, 3u);
    uint _e16 = min(1u, 1u);
    bool _e20 = ((_e15 == 0u) || (_e16 == 0u));
    uint _e21 = (_e20 ? 0u : _e15);
    uint _e22 = (_e20 ? 0u : _e16);
    SetMeshOutputCounts(_e21, _e22);
    if (i_7 == 0xffffffffu) { vertices_1[0] = (MeshVertexOutput_ms_array)0; }
    if ((i_7 < _e21)) {
        uint index_3 = i_7;
        const VertexOutput value_12 = ZeroValueVertexOutput();
        vertices_1[index_3].position_1 = value_12.position;
    }
    if ((i_7 < _e22)) {
        uint index_4 = i_7;
        triangleIndices_1[index_4] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    float2x2 q_1[3];
    for (uint i_31 = 0u; i_31 < 3u; i_31++) {
        q_1[i_31] = array_payload_1.inner[i_31];
    }
    float2 _e8 = (uint(i_7) == 0u ? array_payload_1.inner[min(uint(i_7), 2u)]._m00_m01 : array_payload_1.inner[min(uint(i_7), 2u)]._m10_m11);
    if ((i_7 < _e21)) {
        uint index_5 = i_7;
        const VertexOutput value_13 = ConstructVertexOutput(float4(_e8, q_1[min(uint(i_7), 2u)][1]));
        vertices_1[index_5].position_1 = value_13.position;
    }
    return;
}

[numthreads(4, 1, 1)]
void ts_matrix(uint i_8 : SV_GroupIndex)
{
    if (i_8 == 0) {
        matrix_payload.inner = (float2x2)0;
    }
    GroupMemoryBarrierWithGroupSync();
    float2 _e5 = matrix_payload.inner._m10_m11;
    const uint column_12 = min(uint(i_8), 1u);
    if (column_12 == 0u) { matrix_payload.inner._m00_m01 = _e5; } else { matrix_payload.inner._m10_m11 = _e5; }
    float2x2 _e8 = matrix_payload.inner;
    matrix_payload.inner = mul(2.0, _e8);
    uint3 grid_2 = uint3(1u, 1u, 1u);
    if (any(grid_2 > 256u) || grid_2.x > 1024u / max(grid_2.y, 1u) / max(grid_2.z, 1u)) {
        grid_2 = uint3(0u, 0u, 0u);
    }
    DispatchMesh(grid_2.x, grid_2.y, grid_2.z, matrix_payload);
}

[numthreads(4, 1, 1)]
[outputtopology("triangle")]
void ms_matrix(uint i_9 : SV_GroupIndex, out indices uint3 triangleIndices_2[1], out vertices MeshVertexOutput_ms_matrix vertices_2[3], in payload TaskPayload_1 matrix_payload_1)
{
    uint zero_init_index_2 = (uint)0;

    uint _e13 = min(3u, 3u);
    uint _e14 = min(1u, 1u);
    bool _e18 = ((_e13 == 0u) || (_e14 == 0u));
    uint _e19 = (_e18 ? 0u : _e13);
    uint _e20 = (_e18 ? 0u : _e14);
    SetMeshOutputCounts(_e19, _e20);
    if (i_9 == 0xffffffffu) { vertices_2[0] = (MeshVertexOutput_ms_matrix)0; }
    if ((i_9 < _e19)) {
        uint index_6 = i_9;
        const VertexOutput value_14 = ZeroValueVertexOutput();
        vertices_2[index_6].position_2 = value_14.position;
    }
    if ((i_9 < _e20)) {
        uint index_7 = i_9;
        triangleIndices_2[index_7] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    float2 _e5 = (uint(i_9) == 0u ? matrix_payload_1.inner._m00_m01 : matrix_payload_1.inner._m10_m11);
    float2 _e8 = matrix_payload_1.inner._m10_m11;
    if ((i_9 < _e19)) {
        uint index_8 = i_9;
        const VertexOutput value_15 = ConstructVertexOutput(float4(_e5, _e8));
        vertices_2[index_8].position_2 = value_15.position;
    }
    return;
}
