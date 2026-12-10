struct StructWithMat {
    row_major half4x2 m;
};

struct StructWithArrayOfStructOfMat {
    StructWithMat a[4];
};

struct mat4x2f16_std140_ {
    half2 c_0_;
    half2 c_1_;
    half2 c_2_;
    half2 c_3_;
};

struct StructWithMat_std140_ {
    half2 m_0_;
    half2 m_1_;
    half2 m_2_;
    half2 m_3_;
};

struct StructWithArrayOfStructOfMat_std140_ {
    StructWithMat_std140_ a[4];
};

RWByteAddressBuffer s_m : register(u0);
cbuffer u_m : register(b1) { mat4x2f16_std140_ u_m; }
RWByteAddressBuffer s_sm : register(u0, space1);
cbuffer u_sm : register(b1, space1) { StructWithMat_std140_ u_sm; }
RWByteAddressBuffer s_am : register(u0, space2);
cbuffer u_am : register(b1, space2) { mat4x2f16_std140_ u_am[4]; }
RWByteAddressBuffer s_sasm : register(u0, space3);
cbuffer u_sasm : register(b1, space3) { StructWithArrayOfStructOfMat_std140_ u_sasm; }

StructWithMat ConstructStructWithMat(half4x2 arg0) {
    StructWithMat ret = (StructWithMat)0;
    ret.m = arg0;
    return ret;
}

typedef half4x2 ret_Constructarray4_half4x2_[4];
ret_Constructarray4_half4x2_ Constructarray4_half4x2_(half4x2 arg0, half4x2 arg1, half4x2 arg2, half4x2 arg3) {
    half4x2 ret[4] = { arg0, arg1, arg2, arg3 };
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
    mat4x2f16_std140_ v[4] = (mat4x2f16_std140_[4])0;
    half4x2 local[4] = (half4x2[4])0;
    StructWithMat_std140_ v_1[4] = (StructWithMat_std140_[4])0;
    StructWithMat local_1[4] = (StructWithMat[4])0;
    StructWithMat_std140_ v_2[4] = (StructWithMat_std140_[4])0;
    StructWithMat local_2[4] = (StructWithMat[4])0;

    idx = int(1);
    int _e2 = idx;
    idx = asint(asuint(_e2) - asuint(int(1)));
    mat4x2f16_std140_ _e5 = u_m;
    half2 _e13 = u_m.c_0_;
    int _e14 = idx;
    mat4x2f16_std140_ _e16 = u_m;
    half _e26 = u_m.c_0_.x;
    int _e29 = idx;
    half _e31 = u_m.c_0_[_e29];
    int _e32 = idx;
    mat4x2f16_std140_ _e34 = u_m;
    int _e42 = idx;
    int _e43 = idx;
    mat4x2f16_std140_ _e45 = u_m;
    {
        half4x2 _value2 = half4x2(_e5.c_0_, _e5.c_1_, _e5.c_2_, _e5.c_3_);
        s_m.Store(0, _value2[0]);
        s_m.Store(4, _value2[1]);
        s_m.Store(8, _value2[2]);
        s_m.Store(12, _value2[3]);
    }
    s_m.Store(0, _e13);
    int _e56 = idx;
    s_m.Store(_e56*4, half4x2(_e16.c_0_, _e16.c_1_, _e16.c_2_, _e16.c_3_)[min(uint(_e14), 3u)]);
    s_m.Store(0+0, _e26);
    int _e63 = idx;
    s_m.Store(_e63*2+0, _e31);
    int _e66 = idx;
    s_m.Store(0+_e66*4, half4x2(_e34.c_0_, _e34.c_1_, _e34.c_2_, _e34.c_3_)[min(uint(_e32), 3u)].x);
    int _e70 = idx;
    int _e72 = idx;
    s_m.Store(_e72*2+_e70*4, half4x2(_e45.c_0_, _e45.c_1_, _e45.c_2_, _e45.c_3_)[min(uint(_e42), 3u)][min(uint(_e43), 1u)]);
    idx_1 = int(1);
    int _e76 = idx_1;
    idx_1 = asint(asuint(_e76) - asuint(int(1)));
    StructWithMat_std140_ _e79 = u_sm;
    half2 _e88 = u_sm.m_0_;
    half2 _e90 = u_sm.m_1_;
    half2 _e92 = u_sm.m_2_;
    half2 _e94 = u_sm.m_3_;
    half2 _e98 = u_sm.m_0_;
    int _e99 = idx_1;
    half2 _e102 = u_sm.m_0_;
    half2 _e104 = u_sm.m_1_;
    half2 _e106 = u_sm.m_2_;
    half2 _e108 = u_sm.m_3_;
    half _e114 = u_sm.m_0_.x;
    int _e117 = idx_1;
    half _e119 = u_sm.m_0_[_e117];
    int _e120 = idx_1;
    half2 _e123 = u_sm.m_0_;
    half2 _e125 = u_sm.m_1_;
    half2 _e127 = u_sm.m_2_;
    half2 _e129 = u_sm.m_3_;
    int _e133 = idx_1;
    int _e134 = idx_1;
    half2 _e137 = u_sm.m_0_;
    half2 _e139 = u_sm.m_1_;
    half2 _e141 = u_sm.m_2_;
    half2 _e143 = u_sm.m_3_;
    {
        StructWithMat _value2 = ConstructStructWithMat(half4x2(_e79.m_0_, _e79.m_1_, _e79.m_2_, _e79.m_3_));
        {
            half4x2 _value3 = _value2.m;
            s_sm.Store(0+0, _value3[0]);
            s_sm.Store(0+4, _value3[1]);
            s_sm.Store(0+8, _value3[2]);
            s_sm.Store(0+12, _value3[3]);
        }
    }
    {
        half4x2 _value2 = half4x2(_e88, _e90, _e92, _e94);
        s_sm.Store(0+0, _value2[0]);
        s_sm.Store(0+4, _value2[1]);
        s_sm.Store(0+8, _value2[2]);
        s_sm.Store(0+12, _value2[3]);
    }
    s_sm.Store(0+0, _e98);
    int _e154 = idx_1;
    s_sm.Store(_e154*4+0, half4x2(_e102, _e104, _e106, _e108)[min(uint(_e99), 3u)]);
    s_sm.Store(0+0+0, _e114);
    int _e163 = idx_1;
    s_sm.Store(_e163*2+0+0, _e119);
    int _e167 = idx_1;
    s_sm.Store(0+_e167*4+0, half4x2(_e123, _e125, _e127, _e129)[min(uint(_e120), 3u)].x);
    int _e172 = idx_1;
    int _e174 = idx_1;
    s_sm.Store(_e174*2+_e172*4+0, half4x2(_e137, _e139, _e141, _e143)[min(uint(_e133), 3u)][min(uint(_e134), 1u)]);
    idx_2 = int(1);
    int _e178 = idx_2;
    idx_2 = asint(asuint(_e178) - asuint(int(1)));
    mat4x2f16_std140_ _e181[4] = u_am;
    v = _e181;
    mat4x2f16_std140_ _e183[4] = v;
    local = Constructarray4_half4x2_(half4x2(_e183[0].c_0_, _e183[0].c_1_, _e183[0].c_2_, _e183[0].c_3_), half4x2(_e183[1].c_0_, _e183[1].c_1_, _e183[1].c_2_, _e183[1].c_3_), half4x2(_e183[2].c_0_, _e183[2].c_1_, _e183[2].c_2_, _e183[2].c_3_), half4x2(_e183[3].c_0_, _e183[3].c_1_, _e183[3].c_2_, _e183[3].c_3_));
    half4x2 _e210[4] = local;
    mat4x2f16_std140_ _e213 = u_am[0];
    int _e220 = idx_2;
    mat4x2f16_std140_ _e222 = u_am[_e220];
    half2 _e231 = u_am[0].c_0_;
    int _e234 = idx_2;
    mat4x2f16_std140_ _e235 = u_am[0];
    int _e243 = idx_2;
    half2 _e246 = u_am[_e243].c_0_;
    int _e248 = idx_2;
    int _e250 = idx_2;
    mat4x2f16_std140_ _e251 = u_am[_e248];
    half _e262 = u_am[0].c_0_.x;
    int _e266 = idx_2;
    half _e268 = u_am[0].c_0_[_e266];
    int _e271 = idx_2;
    mat4x2f16_std140_ _e272 = u_am[0];
    int _e282 = idx_2;
    int _e283 = idx_2;
    mat4x2f16_std140_ _e284 = u_am[0];
    int _e293 = idx_2;
    half _e297 = u_am[_e293].c_0_.x;
    int _e299 = idx_2;
    int _e302 = idx_2;
    half _e304 = u_am[_e299].c_0_[_e302];
    int _e306 = idx_2;
    int _e308 = idx_2;
    mat4x2f16_std140_ _e309 = u_am[_e306];
    int _e318 = idx_2;
    int _e320 = idx_2;
    int _e321 = idx_2;
    mat4x2f16_std140_ _e322 = u_am[_e318];
    {
        half4x2 _value2[4] = _e210;
        {
            half4x2 _value3 = _value2[0];
            s_am.Store(0+0, _value3[0]);
            s_am.Store(0+4, _value3[1]);
            s_am.Store(0+8, _value3[2]);
            s_am.Store(0+12, _value3[3]);
        }
        {
            half4x2 _value3 = _value2[1];
            s_am.Store(16+0, _value3[0]);
            s_am.Store(16+4, _value3[1]);
            s_am.Store(16+8, _value3[2]);
            s_am.Store(16+12, _value3[3]);
        }
        {
            half4x2 _value3 = _value2[2];
            s_am.Store(32+0, _value3[0]);
            s_am.Store(32+4, _value3[1]);
            s_am.Store(32+8, _value3[2]);
            s_am.Store(32+12, _value3[3]);
        }
        {
            half4x2 _value3 = _value2[3];
            s_am.Store(48+0, _value3[0]);
            s_am.Store(48+4, _value3[1]);
            s_am.Store(48+8, _value3[2]);
            s_am.Store(48+12, _value3[3]);
        }
    }
    {
        half4x2 _value2 = half4x2(_e213.c_0_, _e213.c_1_, _e213.c_2_, _e213.c_3_);
        s_am.Store(0+0, _value2[0]);
        s_am.Store(0+4, _value2[1]);
        s_am.Store(0+8, _value2[2]);
        s_am.Store(0+12, _value2[3]);
    }
    int _e333 = idx_2;
    {
        half4x2 _value2 = half4x2(_e222.c_0_, _e222.c_1_, _e222.c_2_, _e222.c_3_);
        s_am.Store(_e333*16+0, _value2[0]);
        s_am.Store(_e333*16+4, _value2[1]);
        s_am.Store(_e333*16+8, _value2[2]);
        s_am.Store(_e333*16+12, _value2[3]);
    }
    s_am.Store(0+0, _e231);
    int _e340 = idx_2;
    s_am.Store(_e340*4+0, half4x2(_e235.c_0_, _e235.c_1_, _e235.c_2_, _e235.c_3_)[min(uint(_e234), 3u)]);
    int _e343 = idx_2;
    s_am.Store(0+_e343*16, _e246);
    int _e347 = idx_2;
    int _e349 = idx_2;
    s_am.Store(_e349*4+_e347*16, half4x2(_e251.c_0_, _e251.c_1_, _e251.c_2_, _e251.c_3_)[min(uint(_e250), 3u)]);
    s_am.Store(0+0+0, _e262);
    int _e358 = idx_2;
    s_am.Store(_e358*2+0+0, _e268);
    int _e362 = idx_2;
    s_am.Store(0+_e362*4+0, half4x2(_e272.c_0_, _e272.c_1_, _e272.c_2_, _e272.c_3_)[min(uint(_e271), 3u)].x);
    int _e367 = idx_2;
    int _e369 = idx_2;
    s_am.Store(_e369*2+_e367*4+0, half4x2(_e284.c_0_, _e284.c_1_, _e284.c_2_, _e284.c_3_)[min(uint(_e282), 3u)][min(uint(_e283), 1u)]);
    int _e372 = idx_2;
    s_am.Store(0+0+_e372*16, _e297);
    int _e377 = idx_2;
    int _e380 = idx_2;
    s_am.Store(_e380*2+0+_e377*16, _e304);
    int _e383 = idx_2;
    int _e385 = idx_2;
    s_am.Store(0+_e385*4+_e383*16, half4x2(_e309.c_0_, _e309.c_1_, _e309.c_2_, _e309.c_3_)[min(uint(_e308), 3u)].x);
    int _e389 = idx_2;
    int _e391 = idx_2;
    int _e393 = idx_2;
    s_am.Store(_e393*2+_e391*4+_e389*16, half4x2(_e322.c_0_, _e322.c_1_, _e322.c_2_, _e322.c_3_)[min(uint(_e320), 3u)][min(uint(_e321), 1u)]);
    idx_3 = int(1);
    int _e397 = idx_3;
    idx_3 = asint(asuint(_e397) - asuint(int(1)));
    StructWithArrayOfStructOfMat_std140_ _e400 = u_sasm;
    v_1 = _e400.a;
    StructWithMat_std140_ _e403[4] = v_1;
    local_1 = Constructarray4_StructWithMat_(ConstructStructWithMat(half4x2(_e403[0].m_0_, _e403[0].m_1_, _e403[0].m_2_, _e403[0].m_3_)), ConstructStructWithMat(half4x2(_e403[1].m_0_, _e403[1].m_1_, _e403[1].m_2_, _e403[1].m_3_)), ConstructStructWithMat(half4x2(_e403[2].m_0_, _e403[2].m_1_, _e403[2].m_2_, _e403[2].m_3_)), ConstructStructWithMat(half4x2(_e403[3].m_0_, _e403[3].m_1_, _e403[3].m_2_, _e403[3].m_3_)));
    StructWithMat _e434[4] = local_1;
    StructWithMat_std140_ _e438[4] = u_sasm.a;
    v_2 = _e438;
    StructWithMat_std140_ _e440[4] = v_2;
    local_2 = Constructarray4_StructWithMat_(ConstructStructWithMat(half4x2(_e440[0].m_0_, _e440[0].m_1_, _e440[0].m_2_, _e440[0].m_3_)), ConstructStructWithMat(half4x2(_e440[1].m_0_, _e440[1].m_1_, _e440[1].m_2_, _e440[1].m_3_)), ConstructStructWithMat(half4x2(_e440[2].m_0_, _e440[2].m_1_, _e440[2].m_2_, _e440[2].m_3_)), ConstructStructWithMat(half4x2(_e440[3].m_0_, _e440[3].m_1_, _e440[3].m_2_, _e440[3].m_3_)));
    StructWithMat _e471[4] = local_2;
    half2 _e476 = u_sasm.a[0].m_0_;
    half2 _e478 = u_sasm.a[0].m_1_;
    half2 _e480 = u_sasm.a[0].m_2_;
    half2 _e482 = u_sasm.a[0].m_3_;
    int _e486 = idx_3;
    half2 _e489 = u_sasm.a[_e486].m_0_;
    half2 _e491 = u_sasm.a[_e486].m_1_;
    half2 _e493 = u_sasm.a[_e486].m_2_;
    half2 _e495 = u_sasm.a[_e486].m_3_;
    half2 _e501 = u_sasm.a[0].m_0_;
    int _e505 = idx_3;
    half2 _e507 = u_sasm.a[0].m_0_;
    half2 _e509 = u_sasm.a[0].m_1_;
    half2 _e511 = u_sasm.a[0].m_2_;
    half2 _e513 = u_sasm.a[0].m_3_;
    int _e518 = idx_3;
    half2 _e521 = u_sasm.a[_e518].m_0_;
    int _e524 = idx_3;
    int _e526 = idx_3;
    half2 _e528 = u_sasm.a[_e524].m_0_;
    half2 _e530 = u_sasm.a[_e524].m_1_;
    half2 _e532 = u_sasm.a[_e524].m_2_;
    half2 _e534 = u_sasm.a[_e524].m_3_;
    half _e542 = u_sasm.a[0].m_0_.x;
    int _e547 = idx_3;
    half _e549 = u_sasm.a[0].m_0_[_e547];
    int _e553 = idx_3;
    half2 _e555 = u_sasm.a[0].m_0_;
    half2 _e557 = u_sasm.a[0].m_1_;
    half2 _e559 = u_sasm.a[0].m_2_;
    half2 _e561 = u_sasm.a[0].m_3_;
    int _e568 = idx_3;
    int _e569 = idx_3;
    half2 _e571 = u_sasm.a[0].m_0_;
    half2 _e573 = u_sasm.a[0].m_1_;
    half2 _e575 = u_sasm.a[0].m_2_;
    half2 _e577 = u_sasm.a[0].m_3_;
    int _e583 = idx_3;
    half _e587 = u_sasm.a[_e583].m_0_.x;
    int _e590 = idx_3;
    int _e593 = idx_3;
    half _e595 = u_sasm.a[_e590].m_0_[_e593];
    int _e598 = idx_3;
    int _e600 = idx_3;
    half2 _e602 = u_sasm.a[_e598].m_0_;
    half2 _e604 = u_sasm.a[_e598].m_1_;
    half2 _e606 = u_sasm.a[_e598].m_2_;
    half2 _e608 = u_sasm.a[_e598].m_3_;
    int _e614 = idx_3;
    int _e616 = idx_3;
    int _e617 = idx_3;
    half2 _e619 = u_sasm.a[_e614].m_0_;
    half2 _e621 = u_sasm.a[_e614].m_1_;
    half2 _e623 = u_sasm.a[_e614].m_2_;
    half2 _e625 = u_sasm.a[_e614].m_3_;
    {
        StructWithArrayOfStructOfMat _value2 = ConstructStructWithArrayOfStructOfMat(_e434);
        {
            StructWithMat _value3[4] = _value2.a;
            {
                StructWithMat _value4 = _value3[0];
                {
                    half4x2 _value5 = _value4.m;
                    s_sasm.Store(0+0+0+0, _value5[0]);
                    s_sasm.Store(0+0+0+4, _value5[1]);
                    s_sasm.Store(0+0+0+8, _value5[2]);
                    s_sasm.Store(0+0+0+12, _value5[3]);
                }
            }
            {
                StructWithMat _value4 = _value3[1];
                {
                    half4x2 _value5 = _value4.m;
                    s_sasm.Store(0+16+0+0, _value5[0]);
                    s_sasm.Store(0+16+0+4, _value5[1]);
                    s_sasm.Store(0+16+0+8, _value5[2]);
                    s_sasm.Store(0+16+0+12, _value5[3]);
                }
            }
            {
                StructWithMat _value4 = _value3[2];
                {
                    half4x2 _value5 = _value4.m;
                    s_sasm.Store(0+32+0+0, _value5[0]);
                    s_sasm.Store(0+32+0+4, _value5[1]);
                    s_sasm.Store(0+32+0+8, _value5[2]);
                    s_sasm.Store(0+32+0+12, _value5[3]);
                }
            }
            {
                StructWithMat _value4 = _value3[3];
                {
                    half4x2 _value5 = _value4.m;
                    s_sasm.Store(0+48+0+0, _value5[0]);
                    s_sasm.Store(0+48+0+4, _value5[1]);
                    s_sasm.Store(0+48+0+8, _value5[2]);
                    s_sasm.Store(0+48+0+12, _value5[3]);
                }
            }
        }
    }
    {
        StructWithMat _value2[4] = _e471;
        {
            StructWithMat _value3 = _value2[0];
            {
                half4x2 _value4 = _value3.m;
                s_sasm.Store(0+0+0+0, _value4[0]);
                s_sasm.Store(0+0+0+4, _value4[1]);
                s_sasm.Store(0+0+0+8, _value4[2]);
                s_sasm.Store(0+0+0+12, _value4[3]);
            }
        }
        {
            StructWithMat _value3 = _value2[1];
            {
                half4x2 _value4 = _value3.m;
                s_sasm.Store(0+16+0+0, _value4[0]);
                s_sasm.Store(0+16+0+4, _value4[1]);
                s_sasm.Store(0+16+0+8, _value4[2]);
                s_sasm.Store(0+16+0+12, _value4[3]);
            }
        }
        {
            StructWithMat _value3 = _value2[2];
            {
                half4x2 _value4 = _value3.m;
                s_sasm.Store(0+32+0+0, _value4[0]);
                s_sasm.Store(0+32+0+4, _value4[1]);
                s_sasm.Store(0+32+0+8, _value4[2]);
                s_sasm.Store(0+32+0+12, _value4[3]);
            }
        }
        {
            StructWithMat _value3 = _value2[3];
            {
                half4x2 _value4 = _value3.m;
                s_sasm.Store(0+48+0+0, _value4[0]);
                s_sasm.Store(0+48+0+4, _value4[1]);
                s_sasm.Store(0+48+0+8, _value4[2]);
                s_sasm.Store(0+48+0+12, _value4[3]);
            }
        }
    }
    {
        half4x2 _value2 = half4x2(_e476, _e478, _e480, _e482);
        s_sasm.Store(0+0+0+0, _value2[0]);
        s_sasm.Store(0+0+0+4, _value2[1]);
        s_sasm.Store(0+0+0+8, _value2[2]);
        s_sasm.Store(0+0+0+12, _value2[3]);
    }
    int _e637 = idx_3;
    {
        half4x2 _value2 = half4x2(_e489, _e491, _e493, _e495);
        s_sasm.Store(0+_e637*16+0+0, _value2[0]);
        s_sasm.Store(0+_e637*16+0+4, _value2[1]);
        s_sasm.Store(0+_e637*16+0+8, _value2[2]);
        s_sasm.Store(0+_e637*16+0+12, _value2[3]);
    }
    s_sasm.Store(0+0+0+0, _e501);
    int _e649 = idx_3;
    s_sasm.Store(_e649*4+0+0+0, half4x2(_e507, _e509, _e511, _e513)[min(uint(_e505), 3u)]);
    int _e653 = idx_3;
    s_sasm.Store(0+0+_e653*16+0, _e521);
    int _e659 = idx_3;
    int _e662 = idx_3;
    s_sasm.Store(_e662*4+0+_e659*16+0, half4x2(_e528, _e530, _e532, _e534)[min(uint(_e526), 3u)]);
    s_sasm.Store(0+0+0+0+0, _e542);
    int _e675 = idx_3;
    s_sasm.Store(_e675*2+0+0+0+0, _e549);
    int _e681 = idx_3;
    s_sasm.Store(0+_e681*4+0+0+0, half4x2(_e555, _e557, _e559, _e561)[min(uint(_e553), 3u)].x);
    int _e688 = idx_3;
    int _e690 = idx_3;
    s_sasm.Store(_e690*2+_e688*4+0+0+0, half4x2(_e571, _e573, _e575, _e577)[min(uint(_e568), 3u)][min(uint(_e569), 1u)]);
    int _e694 = idx_3;
    s_sasm.Store(0+0+0+_e694*16+0, _e587);
    int _e701 = idx_3;
    int _e705 = idx_3;
    s_sasm.Store(_e705*2+0+0+_e701*16+0, _e595);
    int _e709 = idx_3;
    int _e712 = idx_3;
    s_sasm.Store(0+_e712*4+0+_e709*16+0, half4x2(_e602, _e604, _e606, _e608)[min(uint(_e600), 3u)].x);
    int _e717 = idx_3;
    int _e720 = idx_3;
    int _e722 = idx_3;
    s_sasm.Store(_e722*2+_e720*4+0+_e717*16+0, half4x2(_e619, _e621, _e623, _e625)[min(uint(_e616), 3u)][min(uint(_e617), 1u)]);
    return;
}
