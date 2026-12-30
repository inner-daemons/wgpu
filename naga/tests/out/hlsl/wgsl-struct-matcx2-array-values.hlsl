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

typedef struct { float2 _0; float2 _1; float2 _2; } __mat3x2_f32;
float2 __get_col_of_mat3x2_f32(__mat3x2_f32 mat, uint idx) {
    switch(idx) {
    case 0: { return mat._0; }
    case 1: { return mat._1; }
    case 2: { return mat._2; }
    default: { return (float2)0; }
    }
}
void __set_col_of_mat3x2_f32(__mat3x2_f32 mat, uint idx, float2 value) {
    switch(idx) {
    case 0: { mat._0 = value; break; }
    case 1: { mat._1 = value; break; }
    case 2: { mat._2 = value; break; }
    }
}
void __set_el_of_mat3x2_f32(__mat3x2_f32 mat, uint idx, uint vec_idx, float value) {
    switch(idx) {
    case 0: { mat._0[vec_idx] = value; break; }
    case 1: { mat._1[vec_idx] = value; break; }
    case 2: { mat._2[vec_idx] = value; break; }
    }
}

struct Inner {
    float2 m_0; float2 m_1;
    __mat2x2_f32 ms[2];
    __mat3x2_f32 mss[2][2];
};

struct S {
    __mat2x2_f32 ms[2];
    Inner inner;
};

RWByteAddressBuffer out_ : register(u0);
RWByteAddressBuffer st : register(u1);
static S pr = (S)0;
groupshared S wg;

float take(float2x2 m_1)
{
    return m_1[1].x;
}

float takes(float2x2 m_2[2])
{
    return m_2[1][0].x;
}

float2x2 ret(S s, uint i_8)
{
    return ((float2x2)s.ms[min(uint(i_8), 1u)]);
}

typedef float2x2 ret_rets[2];
ret_rets rets(S s_1)
{
    return ((float2x2[2])s_1.ms);
}

typedef float2x2 ret_Constructarray2_float2x2_[2];
ret_Constructarray2_float2x2_ Constructarray2_float2x2_(float2x2 arg0, float2x2 arg1) {
    float2x2 ret[2] = { arg0, arg1 };
    return ret;
}

typedef float3x2 ret_Constructarray2_float3x2_[2];
ret_Constructarray2_float3x2_ Constructarray2_float3x2_(float3x2 arg0, float3x2 arg1) {
    float3x2 ret[2] = { arg0, arg1 };
    return ret;
}

typedef float3x2 ret_Constructarray2_array2_float3x2__[2][2];
ret_Constructarray2_array2_float3x2__ Constructarray2_array2_float3x2__(float3x2 arg0[2], float3x2 arg1[2]) {
    float3x2 ret[2][2] = { arg0, arg1 };
    return ret;
}

Inner ConstructInner(float2x2 arg0, float2x2 arg1[2], float3x2 arg2[2][2]) {
    Inner ret = (Inner)0;
    ret.m_0 = arg0[0];
    ret.m_1 = arg0[1];
    ret.ms = (__mat2x2_f32[2])arg1;
    ret.mss = (__mat3x2_f32[2][2])arg2;
    return ret;
}

S ConstructS(float2x2 arg0[2], Inner arg1) {
    S ret = (S)0;
    ret.ms = (__mat2x2_f32[2])arg0;
    ret.inner = arg1;
    return ret;
}

[numthreads(1, 1, 1)]
void value_arg(uint i : SV_GroupIndex)
{
    S s_2 = ConstructS(Constructarray2_float2x2_(float2x2(asfloat(st.Load2(0+0+0)), asfloat(st.Load2(0+0+8))), float2x2(asfloat(st.Load2(0+16+0)), asfloat(st.Load2(0+16+8)))), ConstructInner(float2x2(asfloat(st.Load2(32+0+0)), asfloat(st.Load2(32+0+8))), Constructarray2_float2x2_(float2x2(asfloat(st.Load2(32+16+0+0)), asfloat(st.Load2(32+16+0+8))), float2x2(asfloat(st.Load2(32+16+16+0)), asfloat(st.Load2(32+16+16+8)))), Constructarray2_array2_float3x2__(Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+0+0+0)), asfloat(st.Load2(32+48+0+0+8)), asfloat(st.Load2(32+48+0+0+16))), float3x2(asfloat(st.Load2(32+48+0+24+0)), asfloat(st.Load2(32+48+0+24+8)), asfloat(st.Load2(32+48+0+24+16)))), Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+48+0+0)), asfloat(st.Load2(32+48+48+0+8)), asfloat(st.Load2(32+48+48+0+16))), float3x2(asfloat(st.Load2(32+48+48+24+0)), asfloat(st.Load2(32+48+48+24+8)), asfloat(st.Load2(32+48+48+24+16)))))));
    const float _e7 = take(((float2x2)s_2.ms[min(uint(i), 1u)]));
    out_.Store(0, asuint(_e7));
    return;
}

[numthreads(1, 1, 1)]
void value_let(uint i_1 : SV_GroupIndex)
{
    S s_3 = ConstructS(Constructarray2_float2x2_(float2x2(asfloat(st.Load2(0+0+0)), asfloat(st.Load2(0+0+8))), float2x2(asfloat(st.Load2(0+16+0)), asfloat(st.Load2(0+16+8)))), ConstructInner(float2x2(asfloat(st.Load2(32+0+0)), asfloat(st.Load2(32+0+8))), Constructarray2_float2x2_(float2x2(asfloat(st.Load2(32+16+0+0)), asfloat(st.Load2(32+16+0+8))), float2x2(asfloat(st.Load2(32+16+16+0)), asfloat(st.Load2(32+16+16+8)))), Constructarray2_array2_float3x2__(Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+0+0+0)), asfloat(st.Load2(32+48+0+0+8)), asfloat(st.Load2(32+48+0+0+16))), float3x2(asfloat(st.Load2(32+48+0+24+0)), asfloat(st.Load2(32+48+0+24+8)), asfloat(st.Load2(32+48+0+24+16)))), Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+48+0+0)), asfloat(st.Load2(32+48+48+0+8)), asfloat(st.Load2(32+48+48+0+16))), float3x2(asfloat(st.Load2(32+48+48+24+0)), asfloat(st.Load2(32+48+48+24+8)), asfloat(st.Load2(32+48+48+24+16)))))));
    float2x2 m_3 = ((float2x2)s_3.ms[min(uint(i_1), 1u)]);
    out_.Store(0, asuint(m_3[1].x));
    return;
}

[numthreads(1, 1, 1)]
void value_mul(uint i_2 : SV_GroupIndex)
{
    S s_4 = ConstructS(Constructarray2_float2x2_(float2x2(asfloat(st.Load2(0+0+0)), asfloat(st.Load2(0+0+8))), float2x2(asfloat(st.Load2(0+16+0)), asfloat(st.Load2(0+16+8)))), ConstructInner(float2x2(asfloat(st.Load2(32+0+0)), asfloat(st.Load2(32+0+8))), Constructarray2_float2x2_(float2x2(asfloat(st.Load2(32+16+0+0)), asfloat(st.Load2(32+16+0+8))), float2x2(asfloat(st.Load2(32+16+16+0)), asfloat(st.Load2(32+16+16+8)))), Constructarray2_array2_float3x2__(Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+0+0+0)), asfloat(st.Load2(32+48+0+0+8)), asfloat(st.Load2(32+48+0+0+16))), float3x2(asfloat(st.Load2(32+48+0+24+0)), asfloat(st.Load2(32+48+0+24+8)), asfloat(st.Load2(32+48+0+24+16)))), Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+48+0+0)), asfloat(st.Load2(32+48+48+0+8)), asfloat(st.Load2(32+48+48+0+16))), float3x2(asfloat(st.Load2(32+48+48+24+0)), asfloat(st.Load2(32+48+48+24+8)), asfloat(st.Load2(32+48+48+24+16)))))));
    out_.Store(0, asuint(mul((1.0).xx, ((float2x2)s_4.ms[min(uint(i_2), 1u)])).x));
    return;
}

[numthreads(1, 1, 1)]
void value_ret(uint i_3 : SV_GroupIndex)
{
    S _e4 = ConstructS(Constructarray2_float2x2_(float2x2(asfloat(st.Load2(0+0+0)), asfloat(st.Load2(0+0+8))), float2x2(asfloat(st.Load2(0+16+0)), asfloat(st.Load2(0+16+8)))), ConstructInner(float2x2(asfloat(st.Load2(32+0+0)), asfloat(st.Load2(32+0+8))), Constructarray2_float2x2_(float2x2(asfloat(st.Load2(32+16+0+0)), asfloat(st.Load2(32+16+0+8))), float2x2(asfloat(st.Load2(32+16+16+0)), asfloat(st.Load2(32+16+16+8)))), Constructarray2_array2_float3x2__(Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+0+0+0)), asfloat(st.Load2(32+48+0+0+8)), asfloat(st.Load2(32+48+0+0+16))), float3x2(asfloat(st.Load2(32+48+0+24+0)), asfloat(st.Load2(32+48+0+24+8)), asfloat(st.Load2(32+48+0+24+16)))), Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+48+0+0)), asfloat(st.Load2(32+48+48+0+8)), asfloat(st.Load2(32+48+48+0+16))), float3x2(asfloat(st.Load2(32+48+48+24+0)), asfloat(st.Load2(32+48+48+24+8)), asfloat(st.Load2(32+48+48+24+16)))))));
    const float2x2 _e5 = ret(_e4, i_3);
    out_.Store(0, asuint(_e5[0].x));
    return;
}

[numthreads(1, 1, 1)]
void array_arg()
{
    S s_5 = ConstructS(Constructarray2_float2x2_(float2x2(asfloat(st.Load2(0+0+0)), asfloat(st.Load2(0+0+8))), float2x2(asfloat(st.Load2(0+16+0)), asfloat(st.Load2(0+16+8)))), ConstructInner(float2x2(asfloat(st.Load2(32+0+0)), asfloat(st.Load2(32+0+8))), Constructarray2_float2x2_(float2x2(asfloat(st.Load2(32+16+0+0)), asfloat(st.Load2(32+16+0+8))), float2x2(asfloat(st.Load2(32+16+16+0)), asfloat(st.Load2(32+16+16+8)))), Constructarray2_array2_float3x2__(Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+0+0+0)), asfloat(st.Load2(32+48+0+0+8)), asfloat(st.Load2(32+48+0+0+16))), float3x2(asfloat(st.Load2(32+48+0+24+0)), asfloat(st.Load2(32+48+0+24+8)), asfloat(st.Load2(32+48+0+24+16)))), Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+48+0+0)), asfloat(st.Load2(32+48+48+0+8)), asfloat(st.Load2(32+48+48+0+16))), float3x2(asfloat(st.Load2(32+48+48+24+0)), asfloat(st.Load2(32+48+48+24+8)), asfloat(st.Load2(32+48+48+24+16)))))));
    const float _e5 = takes(((float2x2[2])s_5.ms));
    out_.Store(0, asuint(_e5));
    return;
}

[numthreads(1, 1, 1)]
void array_let()
{
    S s_6 = ConstructS(Constructarray2_float2x2_(float2x2(asfloat(st.Load2(0+0+0)), asfloat(st.Load2(0+0+8))), float2x2(asfloat(st.Load2(0+16+0)), asfloat(st.Load2(0+16+8)))), ConstructInner(float2x2(asfloat(st.Load2(32+0+0)), asfloat(st.Load2(32+0+8))), Constructarray2_float2x2_(float2x2(asfloat(st.Load2(32+16+0+0)), asfloat(st.Load2(32+16+0+8))), float2x2(asfloat(st.Load2(32+16+16+0)), asfloat(st.Load2(32+16+16+8)))), Constructarray2_array2_float3x2__(Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+0+0+0)), asfloat(st.Load2(32+48+0+0+8)), asfloat(st.Load2(32+48+0+0+16))), float3x2(asfloat(st.Load2(32+48+0+24+0)), asfloat(st.Load2(32+48+0+24+8)), asfloat(st.Load2(32+48+0+24+16)))), Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+48+0+0)), asfloat(st.Load2(32+48+48+0+8)), asfloat(st.Load2(32+48+48+0+16))), float3x2(asfloat(st.Load2(32+48+48+24+0)), asfloat(st.Load2(32+48+48+24+8)), asfloat(st.Load2(32+48+48+24+16)))))));
    float2x2 m_4[2] = ((float2x2[2])s_6.ms);
    out_.Store(0, asuint(m_4[1][0].x));
    return;
}

[numthreads(1, 1, 1)]
void array_ret()
{
    S _e3 = ConstructS(Constructarray2_float2x2_(float2x2(asfloat(st.Load2(0+0+0)), asfloat(st.Load2(0+0+8))), float2x2(asfloat(st.Load2(0+16+0)), asfloat(st.Load2(0+16+8)))), ConstructInner(float2x2(asfloat(st.Load2(32+0+0)), asfloat(st.Load2(32+0+8))), Constructarray2_float2x2_(float2x2(asfloat(st.Load2(32+16+0+0)), asfloat(st.Load2(32+16+0+8))), float2x2(asfloat(st.Load2(32+16+16+0)), asfloat(st.Load2(32+16+16+8)))), Constructarray2_array2_float3x2__(Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+0+0+0)), asfloat(st.Load2(32+48+0+0+8)), asfloat(st.Load2(32+48+0+0+16))), float3x2(asfloat(st.Load2(32+48+0+24+0)), asfloat(st.Load2(32+48+0+24+8)), asfloat(st.Load2(32+48+0+24+16)))), Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+48+0+0)), asfloat(st.Load2(32+48+48+0+8)), asfloat(st.Load2(32+48+48+0+16))), float3x2(asfloat(st.Load2(32+48+48+24+0)), asfloat(st.Load2(32+48+48+24+8)), asfloat(st.Load2(32+48+48+24+16)))))));
    const float2x2 _e4[2] = rets(_e3);
    out_.Store(0, asuint(_e4[1][0].x));
    return;
}

[numthreads(1, 1, 1)]
void construct(uint i_4 : SV_GroupIndex)
{
    S s_7 = ConstructS(Constructarray2_float2x2_(float2x2(asfloat(st.Load2(0+0+0)), asfloat(st.Load2(0+0+8))), float2x2(asfloat(st.Load2(0+16+0)), asfloat(st.Load2(0+16+8)))), ConstructInner(float2x2(asfloat(st.Load2(32+0+0)), asfloat(st.Load2(32+0+8))), Constructarray2_float2x2_(float2x2(asfloat(st.Load2(32+16+0+0)), asfloat(st.Load2(32+16+0+8))), float2x2(asfloat(st.Load2(32+16+16+0)), asfloat(st.Load2(32+16+16+8)))), Constructarray2_array2_float3x2__(Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+0+0+0)), asfloat(st.Load2(32+48+0+0+8)), asfloat(st.Load2(32+48+0+0+16))), float3x2(asfloat(st.Load2(32+48+0+24+0)), asfloat(st.Load2(32+48+0+24+8)), asfloat(st.Load2(32+48+0+24+16)))), Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+48+0+0)), asfloat(st.Load2(32+48+48+0+8)), asfloat(st.Load2(32+48+48+0+16))), float3x2(asfloat(st.Load2(32+48+48+24+0)), asfloat(st.Load2(32+48+48+24+8)), asfloat(st.Load2(32+48+48+24+16)))))));
    Inner t = ConstructInner(((float2x2)s_7.ms[min(uint(i_4), 1u)]), ((float2x2[2])s_7.ms), ((float3x2[2][2])s_7.inner.mss));
    out_.Store(0, asuint(t.ms[min(uint(i_4), 1u)]._1.x));
    return;
}

[numthreads(1, 1, 1)]
void array_ctor(uint i_5 : SV_GroupIndex)
{
    S s_8 = ConstructS(Constructarray2_float2x2_(float2x2(asfloat(st.Load2(0+0+0)), asfloat(st.Load2(0+0+8))), float2x2(asfloat(st.Load2(0+16+0)), asfloat(st.Load2(0+16+8)))), ConstructInner(float2x2(asfloat(st.Load2(32+0+0)), asfloat(st.Load2(32+0+8))), Constructarray2_float2x2_(float2x2(asfloat(st.Load2(32+16+0+0)), asfloat(st.Load2(32+16+0+8))), float2x2(asfloat(st.Load2(32+16+16+0)), asfloat(st.Load2(32+16+16+8)))), Constructarray2_array2_float3x2__(Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+0+0+0)), asfloat(st.Load2(32+48+0+0+8)), asfloat(st.Load2(32+48+0+0+16))), float3x2(asfloat(st.Load2(32+48+0+24+0)), asfloat(st.Load2(32+48+0+24+8)), asfloat(st.Load2(32+48+0+24+16)))), Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+48+0+0)), asfloat(st.Load2(32+48+48+0+8)), asfloat(st.Load2(32+48+48+0+16))), float3x2(asfloat(st.Load2(32+48+48+24+0)), asfloat(st.Load2(32+48+48+24+8)), asfloat(st.Load2(32+48+48+24+16)))))));
    float2x2 t_1[2] = Constructarray2_float2x2_(((float2x2)s_8.ms[min(uint(i_5), 1u)]), ((float2x2)s_8.ms[0]));
    out_.Store(0, asuint(t_1[min(uint(i_5), 1u)][1].x));
    return;
}

[numthreads(1, 1, 1)]
void store_local(uint i_6 : SV_GroupIndex)
{
    float2x2 m = (float2x2)0;
    float2x2 n[2] = (float2x2[2])0;
    S q = (S)0;

    S s_9 = ConstructS(Constructarray2_float2x2_(float2x2(asfloat(st.Load2(0+0+0)), asfloat(st.Load2(0+0+8))), float2x2(asfloat(st.Load2(0+16+0)), asfloat(st.Load2(0+16+8)))), ConstructInner(float2x2(asfloat(st.Load2(32+0+0)), asfloat(st.Load2(32+0+8))), Constructarray2_float2x2_(float2x2(asfloat(st.Load2(32+16+0+0)), asfloat(st.Load2(32+16+0+8))), float2x2(asfloat(st.Load2(32+16+16+0)), asfloat(st.Load2(32+16+16+8)))), Constructarray2_array2_float3x2__(Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+0+0+0)), asfloat(st.Load2(32+48+0+0+8)), asfloat(st.Load2(32+48+0+0+16))), float3x2(asfloat(st.Load2(32+48+0+24+0)), asfloat(st.Load2(32+48+0+24+8)), asfloat(st.Load2(32+48+0+24+16)))), Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+48+0+0)), asfloat(st.Load2(32+48+48+0+8)), asfloat(st.Load2(32+48+48+0+16))), float3x2(asfloat(st.Load2(32+48+48+24+0)), asfloat(st.Load2(32+48+48+24+8)), asfloat(st.Load2(32+48+48+24+16)))))));
    m = ((float2x2)s_9.ms[min(uint(i_6), 1u)]);
    n = ((float2x2[2])s_9.ms);
    q.ms = s_9.ms;
    q.ms[min(uint(i_6), 1u)] = (__mat2x2_f32)((float2x2)s_9.ms[0]);
    q.inner.mss[min(uint(i_6), 1u)] = s_9.inner.mss[0];
    float _e25 = m[1].x;
    float _e29 = n[min(uint(i_6), 1u)][1].x;
    float _e35 = __get_col_of_mat2x2_f32(q.ms[min(uint(i_6), 1u)], i_6).x;
    out_.Store(0, asuint(((_e25 + _e29) + _e35)));
    return;
}

[numthreads(1, 1, 1)]
void pointers(uint i_7 : SV_GroupIndex)
{
    [loop]
    for (uint zero_flat_index = i_7; zero_flat_index < 2u; zero_flat_index += 1u) {
        uint zero_index = zero_flat_index;
        wg.ms[zero_index] = (__mat2x2_f32)0;
    }
    if (i_7 == 0) {
        wg.inner.m_0 = (float2)0;
    }
    if (i_7 == 0) {
        wg.inner.m_1 = (float2)0;
    }
    [loop]
    for (uint zero_flat_index_1 = i_7; zero_flat_index_1 < 2u; zero_flat_index_1 += 1u) {
        uint zero_index_1 = zero_flat_index_1;
        wg.inner.ms[zero_index_1] = (__mat2x2_f32)0;
    }
    [loop]
    for (uint zero_flat_index_2 = i_7; zero_flat_index_2 < 4u; zero_flat_index_2 += 1u) {
        uint zero_index_2 = zero_flat_index_2 / 2u;
        uint zero_index_3 = zero_flat_index_2 % 2u;
        wg.inner.mss[zero_index_2][zero_index_3] = (__mat3x2_f32)0;
    }
    GroupMemoryBarrierWithGroupSync();
    S _e3 = ConstructS(Constructarray2_float2x2_(float2x2(asfloat(st.Load2(0+0+0)), asfloat(st.Load2(0+0+8))), float2x2(asfloat(st.Load2(0+16+0)), asfloat(st.Load2(0+16+8)))), ConstructInner(float2x2(asfloat(st.Load2(32+0+0)), asfloat(st.Load2(32+0+8))), Constructarray2_float2x2_(float2x2(asfloat(st.Load2(32+16+0+0)), asfloat(st.Load2(32+16+0+8))), float2x2(asfloat(st.Load2(32+16+16+0)), asfloat(st.Load2(32+16+16+8)))), Constructarray2_array2_float3x2__(Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+0+0+0)), asfloat(st.Load2(32+48+0+0+8)), asfloat(st.Load2(32+48+0+0+16))), float3x2(asfloat(st.Load2(32+48+0+24+0)), asfloat(st.Load2(32+48+0+24+8)), asfloat(st.Load2(32+48+0+24+16)))), Constructarray2_float3x2_(float3x2(asfloat(st.Load2(32+48+48+0+0)), asfloat(st.Load2(32+48+48+0+8)), asfloat(st.Load2(32+48+48+0+16))), float3x2(asfloat(st.Load2(32+48+48+24+0)), asfloat(st.Load2(32+48+48+24+8)), asfloat(st.Load2(32+48+48+24+16)))))));
    pr = _e3;
    S _e6 = pr;
    wg = _e6;
    float2x2 _e12 = ((float2x2)pr.ms[min(uint(i_7), 1u)]);
    const float _e13 = take(_e12);
    float2x2 _e16[2] = ((float2x2[2])pr.ms);
    const float _e17 = takes(_e16);
    float2x2 _e22 = ((float2x2)wg.ms[min(uint(i_7), 1u)]);
    const float _e23 = take(_e22);
    float2x2 _e28[2] = ((float2x2[2])wg.inner.ms);
    const float _e29 = takes(_e28);
    out_.Store(0, asuint((((_e13 + _e17) + _e23) + _e29)));
    return;
}
