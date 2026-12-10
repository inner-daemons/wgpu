struct StructWithMat {
    row_major float2x2 m;
};

struct StructWithArrayOfStructOfMat {
    StructWithMat a[4];
};

struct mat2x2f32_std140_ {
    float2 c_0_;
    float2 c_1_;
};

struct StructWithMat_std140_ {
    float2 m_0_;
    float2 m_1_;
};

struct StructWithArrayOfStructOfMat_std140_ {
    StructWithMat_std140_ a[4];
};

RWByteAddressBuffer s_m : register(u0);
cbuffer u_m : register(b1) { mat2x2f32_std140_ u_m; }
RWByteAddressBuffer s_sm : register(u0, space1);
cbuffer u_sm : register(b1, space1) { StructWithMat_std140_ u_sm; }
RWByteAddressBuffer s_am : register(u0, space2);
cbuffer u_am : register(b1, space2) { mat2x2f32_std140_ u_am[4]; }
RWByteAddressBuffer s_sasm : register(u0, space3);
cbuffer u_sasm : register(b1, space3) { StructWithArrayOfStructOfMat_std140_ u_sasm; }

StructWithMat ConstructStructWithMat(float2x2 arg0) {
    StructWithMat ret = (StructWithMat)0;
    ret.m = arg0;
    return ret;
}

typedef float2x2 ret_Constructarray4_float2x2_[4];
ret_Constructarray4_float2x2_ Constructarray4_float2x2_(float2x2 arg0, float2x2 arg1, float2x2 arg2, float2x2 arg3) {
    float2x2 ret[4] = { arg0, arg1, arg2, arg3 };
    return ret;
}

typedef StructWithMat ret_Constructarray4_StructWithMat_[4];
ret_Constructarray4_StructWithMat_ Constructarray4_StructWithMat_(StructWithMat arg0, StructWithMat arg1, StructWithMat arg2, StructWithMat arg3) {
    StructWithMat ret[4] = { arg0, arg1, arg2, arg3 };
    return ret;
}

StructWithArrayOfStructOfMat ConstructStructWithArrayOfStructOfMat(StructWithMat arg0[4]) {
    StructWithArrayOfStructOfMat ret = (StructWithArrayOfStructOfMat)0;
    ret.a = arg0;
    return ret;
}

[numthreads(1, 1, 1)]
void main()
{
    int idx = (int)0;
    int idx_1 = (int)0;
    int idx_2 = (int)0;
    int idx_3 = (int)0;
    mat2x2f32_std140_ v[4] = (mat2x2f32_std140_[4])0;
    float2x2 local[4] = (float2x2[4])0;
    StructWithMat_std140_ v_1[4] = (StructWithMat_std140_[4])0;
    StructWithMat local_1[4] = (StructWithMat[4])0;
    StructWithMat_std140_ v_2[4] = (StructWithMat_std140_[4])0;
    StructWithMat local_2[4] = (StructWithMat[4])0;

    idx = int(1);
    int _e2 = idx;
    idx = asint(asuint(_e2) - asuint(int(1)));
    mat2x2f32_std140_ _e5 = u_m;
    float2 _e11 = u_m.c_0_;
    int _e12 = idx;
    mat2x2f32_std140_ _e14 = u_m;
    float _e22 = u_m.c_0_.x;
    int _e25 = idx;
    float _e27 = u_m.c_0_[_e25];
    int _e28 = idx;
    mat2x2f32_std140_ _e30 = u_m;
    int _e36 = idx;
    int _e37 = idx;
    mat2x2f32_std140_ _e39 = u_m;
    {
        float2x2 _value2 = float2x2(_e5.c_0_, _e5.c_1_);
        s_m.Store2(0, asuint(_value2[0]));
        s_m.Store2(8, asuint(_value2[1]));
    }
    s_m.Store2(0, asuint(_e11));
    int _e48 = idx;
    s_m.Store2(_e48*8, asuint(float2x2(_e14.c_0_, _e14.c_1_)[min(uint(_e12), 1u)]));
    s_m.Store(0+0, asuint(_e22));
    int _e55 = idx;
    s_m.Store(_e55*4+0, asuint(_e27));
    int _e58 = idx;
    s_m.Store(0+_e58*8, asuint(float2x2(_e30.c_0_, _e30.c_1_)[min(uint(_e28), 1u)].x));
    int _e62 = idx;
    int _e64 = idx;
    s_m.Store(_e64*4+_e62*8, asuint(float2x2(_e39.c_0_, _e39.c_1_)[min(uint(_e36), 1u)][min(uint(_e37), 1u)]));
    idx_1 = int(1);
    int _e68 = idx_1;
    idx_1 = asint(asuint(_e68) - asuint(int(1)));
    StructWithMat_std140_ _e71 = u_sm;
    float2 _e78 = u_sm.m_0_;
    float2 _e80 = u_sm.m_1_;
    float2 _e84 = u_sm.m_0_;
    int _e85 = idx_1;
    float2 _e88 = u_sm.m_0_;
    float2 _e90 = u_sm.m_1_;
    float _e96 = u_sm.m_0_.x;
    int _e99 = idx_1;
    float _e101 = u_sm.m_0_[_e99];
    int _e102 = idx_1;
    float2 _e105 = u_sm.m_0_;
    float2 _e107 = u_sm.m_1_;
    int _e111 = idx_1;
    int _e112 = idx_1;
    float2 _e115 = u_sm.m_0_;
    float2 _e117 = u_sm.m_1_;
    {
        StructWithMat _value2 = ConstructStructWithMat(float2x2(_e71.m_0_, _e71.m_1_));
        {
            float2x2 _value3 = _value2.m;
            s_sm.Store2(0+0, asuint(_value3[0]));
            s_sm.Store2(0+8, asuint(_value3[1]));
        }
    }
    {
        float2x2 _value2 = float2x2(_e78, _e80);
        s_sm.Store2(0+0, asuint(_value2[0]));
        s_sm.Store2(0+8, asuint(_value2[1]));
    }
    s_sm.Store2(0+0, asuint(_e84));
    int _e128 = idx_1;
    s_sm.Store2(_e128*8+0, asuint(float2x2(_e88, _e90)[min(uint(_e85), 1u)]));
    s_sm.Store(0+0+0, asuint(_e96));
    int _e137 = idx_1;
    s_sm.Store(_e137*4+0+0, asuint(_e101));
    int _e141 = idx_1;
    s_sm.Store(0+_e141*8+0, asuint(float2x2(_e105, _e107)[min(uint(_e102), 1u)].x));
    int _e146 = idx_1;
    int _e148 = idx_1;
    s_sm.Store(_e148*4+_e146*8+0, asuint(float2x2(_e115, _e117)[min(uint(_e111), 1u)][min(uint(_e112), 1u)]));
    idx_2 = int(1);
    int _e152 = idx_2;
    idx_2 = asint(asuint(_e152) - asuint(int(1)));
    mat2x2f32_std140_ _e155[4] = u_am;
    v = _e155;
    mat2x2f32_std140_ _e157[4] = v;
    local = Constructarray4_float2x2_(float2x2(_e157[0].c_0_, _e157[0].c_1_), float2x2(_e157[1].c_0_, _e157[1].c_1_), float2x2(_e157[2].c_0_, _e157[2].c_1_), float2x2(_e157[3].c_0_, _e157[3].c_1_));
    float2x2 _e176[4] = local;
    mat2x2f32_std140_ _e179 = u_am[0];
    int _e184 = idx_2;
    mat2x2f32_std140_ _e186 = u_am[_e184];
    float2 _e193 = u_am[0].c_0_;
    int _e196 = idx_2;
    mat2x2f32_std140_ _e197 = u_am[0];
    int _e203 = idx_2;
    float2 _e206 = u_am[_e203].c_0_;
    int _e208 = idx_2;
    int _e210 = idx_2;
    mat2x2f32_std140_ _e211 = u_am[_e208];
    float _e220 = u_am[0].c_0_.x;
    int _e224 = idx_2;
    float _e226 = u_am[0].c_0_[_e224];
    int _e229 = idx_2;
    mat2x2f32_std140_ _e230 = u_am[0];
    int _e238 = idx_2;
    int _e239 = idx_2;
    mat2x2f32_std140_ _e240 = u_am[0];
    int _e247 = idx_2;
    float _e251 = u_am[_e247].c_0_.x;
    int _e253 = idx_2;
    int _e256 = idx_2;
    float _e258 = u_am[_e253].c_0_[_e256];
    int _e260 = idx_2;
    int _e262 = idx_2;
    mat2x2f32_std140_ _e263 = u_am[_e260];
    int _e270 = idx_2;
    int _e272 = idx_2;
    int _e273 = idx_2;
    mat2x2f32_std140_ _e274 = u_am[_e270];
    {
        float2x2 _value2[4] = _e176;
        {
            float2x2 _value3 = _value2[0];
            s_am.Store2(0+0, asuint(_value3[0]));
            s_am.Store2(0+8, asuint(_value3[1]));
        }
        {
            float2x2 _value3 = _value2[1];
            s_am.Store2(16+0, asuint(_value3[0]));
            s_am.Store2(16+8, asuint(_value3[1]));
        }
        {
            float2x2 _value3 = _value2[2];
            s_am.Store2(32+0, asuint(_value3[0]));
            s_am.Store2(32+8, asuint(_value3[1]));
        }
        {
            float2x2 _value3 = _value2[3];
            s_am.Store2(48+0, asuint(_value3[0]));
            s_am.Store2(48+8, asuint(_value3[1]));
        }
    }
    {
        float2x2 _value2 = float2x2(_e179.c_0_, _e179.c_1_);
        s_am.Store2(0+0, asuint(_value2[0]));
        s_am.Store2(0+8, asuint(_value2[1]));
    }
    int _e283 = idx_2;
    {
        float2x2 _value2 = float2x2(_e186.c_0_, _e186.c_1_);
        s_am.Store2(_e283*16+0, asuint(_value2[0]));
        s_am.Store2(_e283*16+8, asuint(_value2[1]));
    }
    s_am.Store2(0+0, asuint(_e193));
    int _e290 = idx_2;
    s_am.Store2(_e290*8+0, asuint(float2x2(_e197.c_0_, _e197.c_1_)[min(uint(_e196), 1u)]));
    int _e293 = idx_2;
    s_am.Store2(0+_e293*16, asuint(_e206));
    int _e297 = idx_2;
    int _e299 = idx_2;
    s_am.Store2(_e299*8+_e297*16, asuint(float2x2(_e211.c_0_, _e211.c_1_)[min(uint(_e210), 1u)]));
    s_am.Store(0+0+0, asuint(_e220));
    int _e308 = idx_2;
    s_am.Store(_e308*4+0+0, asuint(_e226));
    int _e312 = idx_2;
    s_am.Store(0+_e312*8+0, asuint(float2x2(_e230.c_0_, _e230.c_1_)[min(uint(_e229), 1u)].x));
    int _e317 = idx_2;
    int _e319 = idx_2;
    s_am.Store(_e319*4+_e317*8+0, asuint(float2x2(_e240.c_0_, _e240.c_1_)[min(uint(_e238), 1u)][min(uint(_e239), 1u)]));
    int _e322 = idx_2;
    s_am.Store(0+0+_e322*16, asuint(_e251));
    int _e327 = idx_2;
    int _e330 = idx_2;
    s_am.Store(_e330*4+0+_e327*16, asuint(_e258));
    int _e333 = idx_2;
    int _e335 = idx_2;
    s_am.Store(0+_e335*8+_e333*16, asuint(float2x2(_e263.c_0_, _e263.c_1_)[min(uint(_e262), 1u)].x));
    int _e339 = idx_2;
    int _e341 = idx_2;
    int _e343 = idx_2;
    s_am.Store(_e343*4+_e341*8+_e339*16, asuint(float2x2(_e274.c_0_, _e274.c_1_)[min(uint(_e272), 1u)][min(uint(_e273), 1u)]));
    idx_3 = int(1);
    int _e347 = idx_3;
    idx_3 = asint(asuint(_e347) - asuint(int(1)));
    StructWithArrayOfStructOfMat_std140_ _e350 = u_sasm;
    v_1 = _e350.a;
    StructWithMat_std140_ _e353[4] = v_1;
    local_1 = Constructarray4_StructWithMat_(ConstructStructWithMat(float2x2(_e353[0].m_0_, _e353[0].m_1_)), ConstructStructWithMat(float2x2(_e353[1].m_0_, _e353[1].m_1_)), ConstructStructWithMat(float2x2(_e353[2].m_0_, _e353[2].m_1_)), ConstructStructWithMat(float2x2(_e353[3].m_0_, _e353[3].m_1_)));
    StructWithMat _e376[4] = local_1;
    StructWithMat_std140_ _e380[4] = u_sasm.a;
    v_2 = _e380;
    StructWithMat_std140_ _e382[4] = v_2;
    local_2 = Constructarray4_StructWithMat_(ConstructStructWithMat(float2x2(_e382[0].m_0_, _e382[0].m_1_)), ConstructStructWithMat(float2x2(_e382[1].m_0_, _e382[1].m_1_)), ConstructStructWithMat(float2x2(_e382[2].m_0_, _e382[2].m_1_)), ConstructStructWithMat(float2x2(_e382[3].m_0_, _e382[3].m_1_)));
    StructWithMat _e405[4] = local_2;
    float2 _e410 = u_sasm.a[0].m_0_;
    float2 _e412 = u_sasm.a[0].m_1_;
    int _e416 = idx_3;
    float2 _e419 = u_sasm.a[_e416].m_0_;
    float2 _e421 = u_sasm.a[_e416].m_1_;
    float2 _e427 = u_sasm.a[0].m_0_;
    int _e431 = idx_3;
    float2 _e433 = u_sasm.a[0].m_0_;
    float2 _e435 = u_sasm.a[0].m_1_;
    int _e440 = idx_3;
    float2 _e443 = u_sasm.a[_e440].m_0_;
    int _e446 = idx_3;
    int _e448 = idx_3;
    float2 _e450 = u_sasm.a[_e446].m_0_;
    float2 _e452 = u_sasm.a[_e446].m_1_;
    float _e460 = u_sasm.a[0].m_0_.x;
    int _e465 = idx_3;
    float _e467 = u_sasm.a[0].m_0_[_e465];
    int _e471 = idx_3;
    float2 _e473 = u_sasm.a[0].m_0_;
    float2 _e475 = u_sasm.a[0].m_1_;
    int _e482 = idx_3;
    int _e483 = idx_3;
    float2 _e485 = u_sasm.a[0].m_0_;
    float2 _e487 = u_sasm.a[0].m_1_;
    int _e493 = idx_3;
    float _e497 = u_sasm.a[_e493].m_0_.x;
    int _e500 = idx_3;
    int _e503 = idx_3;
    float _e505 = u_sasm.a[_e500].m_0_[_e503];
    int _e508 = idx_3;
    int _e510 = idx_3;
    float2 _e512 = u_sasm.a[_e508].m_0_;
    float2 _e514 = u_sasm.a[_e508].m_1_;
    int _e520 = idx_3;
    int _e522 = idx_3;
    int _e523 = idx_3;
    float2 _e525 = u_sasm.a[_e520].m_0_;
    float2 _e527 = u_sasm.a[_e520].m_1_;
    {
        StructWithArrayOfStructOfMat _value2 = ConstructStructWithArrayOfStructOfMat(_e376);
        {
            StructWithMat _value3[4] = _value2.a;
            {
                StructWithMat _value4 = _value3[0];
                {
                    float2x2 _value5 = _value4.m;
                    s_sasm.Store2(0+0+0+0, asuint(_value5[0]));
                    s_sasm.Store2(0+0+0+8, asuint(_value5[1]));
                }
            }
            {
                StructWithMat _value4 = _value3[1];
                {
                    float2x2 _value5 = _value4.m;
                    s_sasm.Store2(0+16+0+0, asuint(_value5[0]));
                    s_sasm.Store2(0+16+0+8, asuint(_value5[1]));
                }
            }
            {
                StructWithMat _value4 = _value3[2];
                {
                    float2x2 _value5 = _value4.m;
                    s_sasm.Store2(0+32+0+0, asuint(_value5[0]));
                    s_sasm.Store2(0+32+0+8, asuint(_value5[1]));
                }
            }
            {
                StructWithMat _value4 = _value3[3];
                {
                    float2x2 _value5 = _value4.m;
                    s_sasm.Store2(0+48+0+0, asuint(_value5[0]));
                    s_sasm.Store2(0+48+0+8, asuint(_value5[1]));
                }
            }
        }
    }
    {
        StructWithMat _value2[4] = _e405;
        {
            StructWithMat _value3 = _value2[0];
            {
                float2x2 _value4 = _value3.m;
                s_sasm.Store2(0+0+0+0, asuint(_value4[0]));
                s_sasm.Store2(0+0+0+8, asuint(_value4[1]));
            }
        }
        {
            StructWithMat _value3 = _value2[1];
            {
                float2x2 _value4 = _value3.m;
                s_sasm.Store2(0+16+0+0, asuint(_value4[0]));
                s_sasm.Store2(0+16+0+8, asuint(_value4[1]));
            }
        }
        {
            StructWithMat _value3 = _value2[2];
            {
                float2x2 _value4 = _value3.m;
                s_sasm.Store2(0+32+0+0, asuint(_value4[0]));
                s_sasm.Store2(0+32+0+8, asuint(_value4[1]));
            }
        }
        {
            StructWithMat _value3 = _value2[3];
            {
                float2x2 _value4 = _value3.m;
                s_sasm.Store2(0+48+0+0, asuint(_value4[0]));
                s_sasm.Store2(0+48+0+8, asuint(_value4[1]));
            }
        }
    }
    {
        float2x2 _value2 = float2x2(_e410, _e412);
        s_sasm.Store2(0+0+0+0, asuint(_value2[0]));
        s_sasm.Store2(0+0+0+8, asuint(_value2[1]));
    }
    int _e539 = idx_3;
    {
        float2x2 _value2 = float2x2(_e419, _e421);
        s_sasm.Store2(0+_e539*16+0+0, asuint(_value2[0]));
        s_sasm.Store2(0+_e539*16+0+8, asuint(_value2[1]));
    }
    s_sasm.Store2(0+0+0+0, asuint(_e427));
    int _e551 = idx_3;
    s_sasm.Store2(_e551*8+0+0+0, asuint(float2x2(_e433, _e435)[min(uint(_e431), 1u)]));
    int _e555 = idx_3;
    s_sasm.Store2(0+0+_e555*16+0, asuint(_e443));
    int _e561 = idx_3;
    int _e564 = idx_3;
    s_sasm.Store2(_e564*8+0+_e561*16+0, asuint(float2x2(_e450, _e452)[min(uint(_e448), 1u)]));
    s_sasm.Store(0+0+0+0+0, asuint(_e460));
    int _e577 = idx_3;
    s_sasm.Store(_e577*4+0+0+0+0, asuint(_e467));
    int _e583 = idx_3;
    s_sasm.Store(0+_e583*8+0+0+0, asuint(float2x2(_e473, _e475)[min(uint(_e471), 1u)].x));
    int _e590 = idx_3;
    int _e592 = idx_3;
    s_sasm.Store(_e592*4+_e590*8+0+0+0, asuint(float2x2(_e485, _e487)[min(uint(_e482), 1u)][min(uint(_e483), 1u)]));
    int _e596 = idx_3;
    s_sasm.Store(0+0+0+_e596*16+0, asuint(_e497));
    int _e603 = idx_3;
    int _e607 = idx_3;
    s_sasm.Store(_e607*4+0+0+_e603*16+0, asuint(_e505));
    int _e611 = idx_3;
    int _e614 = idx_3;
    s_sasm.Store(0+_e614*8+0+_e611*16+0, asuint(float2x2(_e512, _e514)[min(uint(_e510), 1u)].x));
    int _e619 = idx_3;
    int _e622 = idx_3;
    int _e624 = idx_3;
    s_sasm.Store(_e624*4+_e622*8+0+_e619*16+0, asuint(float2x2(_e525, _e527)[min(uint(_e522), 1u)][min(uint(_e523), 1u)]));
    return;
}
