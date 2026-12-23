/* Smoke test: call each exported function once with a small valid input and check the status. */
#include <stdio.h>
#include <string.h>

#include "ricemath_nufft.h"

#define CAP 1048576

static int check_status(int32_t status, const rm_nufft_error *error, const char *call)
{
    if (status != RM_NUFFT_OK) {
        (void)printf("%.40s: %d %s %s\n", call, (int)status, error->name, error->reason);
    }
    return (int)status;
}

#define CALL(x) bad |= check_status((x), &e, #x)

#define SMOKE(TAG, T, S, CX, CV, PL)                                                           \
    static int smoke_##TAG(void)                                                                \
    {                                                                                           \
        static CX scratch[CAP];                                                                 \
        static CX out[64];                                                                      \
        static CV var[64];                                                                      \
        static CX out2[64];                                                                     \
        static size_t order[8];                                                                 \
        const T pts[3] = {(T)0.25, (T)0.5, (T)-0.5};                                            \
        const T tg[3] = {(T)1.0, (T)0.0, (T)2.0};                                               \
        const T zero[3] = {(T)0.0, (T)0.0, (T)0.0};                                             \
        const CX one = {(T)1.0, (T)0.0};                                                        \
        const CX ones[8] = {{(T)1.0, (T)0.0}, {(T)1.0, (T)0.0}, {(T)1.0, (T)0.0},               \
                            {(T)1.0, (T)0.0}, {(T)1.0, (T)0.0}, {(T)1.0, (T)0.0},               \
                            {(T)1.0, (T)0.0}, {(T)1.0, (T)0.0}};                                \
        const CX sd = {(T)0.1, (T)0.1};                                                         \
        const size_t shape[3] = {2, 2, 2};                                                      \
        const T eps = (T)1e-4;                                                                  \
        size_t len = 0;                                                                         \
        int bad = 0;                                                                            \
        rm_nufft_error e;                                                                       \
        PL p;                                                                                   \
        CV cv = {(T)0.01, (T)0.01, (T)0.0};                                                     \
        memset(&e, 0, sizeof e);                                                                \
        CALL(rm_nufft_nudft1_direct##S(pts, 1, &one, 1, 1, out, 3, &e));                       \
        CALL(rm_nufft_nudft2_direct##S(pts, 1, ones, 3, 1, out, 1, &e));                       \
        CALL(rm_nufft_nudft1_direct_u##S(pts, 1, &one, 1, &sd, 1, zero, 1, 1, out, 3, var, 3, \
                                           &e));                                                 \
        CALL(rm_nufft_scratch_len##S(3, eps, &len, &e));                                       \
        if (len > CAP) { (void)printf("cap %lu\n", (unsigned long)len); return 1; }                                                            \
        CALL(rm_nufft_nufft1##S(pts, 1, &one, 1, 1, eps, out, 3, scratch, len, &e));           \
        CALL(rm_nufft_nufft2##S(pts, 1, ones, 3, 1, eps, out, 1, scratch, len, &e));           \
        CALL(rm_nufft_nufft1_u##S(pts, 1, &one, 1, &sd, 1, zero, 1, 1, eps, out, 3, var, 3,   \
                                    scratch, len, &e));                                          \
        CALL(rm_nufft_nufft2_u##S(pts, 1, ones, 3, &sd, 1, zero, 1, 1, eps, out, 1, var, 1,   \
                                    scratch, len, &e));                                          \
        CALL(rm_nufft_grid_scratch_len_2d##S(shape, eps, &len, &e));                           \
        if (len > CAP) { (void)printf("cap %lu\n", (unsigned long)len); return 1; }                                                            \
        CALL(rm_nufft_nufft1_2d##S(pts, 1, &one, 1, shape, 1, eps, out, 4, scratch, len, &e)); \
        CALL(rm_nufft_nufft2_2d##S(pts, 1, ones, 4, shape, 1, eps, out, 1, scratch, len, &e)); \
        CALL(rm_nufft_nufft1_2d_u##S(pts, 1, &one, 1, &sd, 1, zero, 1, shape, 1, eps, out, 4, \
                                       var, 4, scratch, len, &e));                               \
        CALL(rm_nufft_nufft2_2d_u##S(pts, 1, ones, 4, &sd, 1, zero, 1, shape, 1, eps, out, 1, \
                                       var, 1, scratch, len, &e));                               \
        CALL(rm_nufft_grid_scratch_len_3d##S(shape, eps, &len, &e));                           \
        if (len > CAP) { (void)printf("cap %lu\n", (unsigned long)len); return 1; }                                                            \
        CALL(rm_nufft_nufft1_3d##S(pts, 1, &one, 1, shape, 1, eps, out, 8, scratch, len, &e)); \
        CALL(rm_nufft_nufft2_3d##S(pts, 1, ones, 8, shape, 1, eps, out, 1, scratch, len, &e)); \
        CALL(rm_nufft_nufft1_3d_u##S(pts, 1, &one, 1, &sd, 1, zero, 1, shape, 1, eps, out, 8, \
                                       var, 8, scratch, len, &e));                               \
        CALL(rm_nufft_nufft2_3d_u##S(pts, 1, ones, 8, &sd, 1, zero, 1, shape, 1, eps, out, 1, \
                                       var, 1, scratch, len, &e));                               \
        CALL(rm_nufft_nufft3_scratch_len_1d##S(pts, 1, tg, 3, eps, &len, &e));                 \
        if (len > CAP) { (void)printf("cap %lu\n", (unsigned long)len); return 1; }                                                            \
        CALL(rm_nufft_nufft3_1d##S(pts, 1, &one, 1, tg, 3, 1, eps, out, 3, scratch, len, &e)); \
        CALL(rm_nufft_nufft3_1d_u##S(pts, 1, &one, 1, &sd, 1, zero, 1, tg, 3, 1, eps, out, 3, \
                                       var, 3, scratch, len, &e));                               \
        CALL(rm_nufft_nufft3_scratch_len_2d##S(pts, 1, tg, 1, eps, &len, &e));                 \
        if (len > CAP) { (void)printf("cap %lu\n", (unsigned long)len); return 1; }                                                            \
        CALL(rm_nufft_nufft3_2d##S(pts, 1, &one, 1, tg, 1, 1, eps, out, 1, scratch, len, &e)); \
        CALL(rm_nufft_nufft3_2d_u##S(pts, 1, &one, 1, &sd, 1, zero, 1, tg, 1, 1, eps, out, 1, \
                                       var, 1, scratch, len, &e));                               \
        CALL(rm_nufft_nufft3_scratch_len_3d##S(pts, 1, tg, 1, eps, &len, &e));                 \
        if (len > CAP) { (void)printf("cap %lu\n", (unsigned long)len); return 1; }                                                            \
        CALL(rm_nufft_nufft3_3d##S(pts, 1, &one, 1, tg, 1, 1, eps, out, 1, scratch, len, &e)); \
        CALL(rm_nufft_nufft3_3d_u##S(pts, 1, &one, 1, &sd, 1, zero, 1, tg, 1, 1, eps, out, 1, \
                                       var, 1, scratch, len, &e));                               \
        CALL(rm_nufft_scratch_len##S(3, eps, &len, &e));                                       \
        CALL(rm_nufft_nufft1_batch##S(pts, 1, ones, 2, 2, 1, eps, 0, out2, 6, order, 8,       \
                                        scratch, len, &e));                                      \
        CALL(rm_nufft_nufft2_batch##S(pts, 1, ones, 6, 2, 1, eps, 1, out2, 2, order, 8,       \
                                        scratch, len, &e));                                      \
        CALL(rm_nufft_nufft1_batch_u##S(pts, 1, ones, 2, &sd, 1, zero, 1, 2, 1, eps, 0, out2, \
                                          6, var, 3, order, 8, scratch, len, &e));               \
        CALL(rm_nufft_nufft2_batch_u##S(pts, 1, ones, 6, &sd, 1, zero, 1, 2, 1, eps, 0, out2, \
                                          2, var, 1, order, 8, scratch, len, &e));               \
        CALL(rm_nufft_polar##S(one, cv, &p, &e));                                          \
        if (bad != 0) {                                                                         \
            (void)printf("status %d: %s %s\n", (int)bad, e.name, e.reason);                     \
            return 1;                                                                           \
        }                                                                                       \
        return 0;                                                                               \
    }

#define NULL_SMOKE(TAG, T, S, CX)                                                               \
    static int null_smoke_##TAG(void)                                                           \
    {                                                                                          \
        const T pts[1] = {(T)0.25};                                                             \
        CX out[3] = {{(T)5.0, (T)0.0}, {(T)0.0, (T)0.0}, {(T)0.0, (T)0.0}};                     \
        rm_nufft_error e = {0};                                                                 \
        if (rm_nufft_nudft1_direct##S(pts, 1, NULL, 1, 1, out, 3, &e) != RM_NUFFT_NULL_POINTER    \
            || e.kind != RM_NUFFT_NULL_POINTER || strcmp(e.name, "strengths") != 0                \
            || out[0].re != (T)5.0) {                                                           \
            return 1;                                                                          \
        }                                                                                      \
        return 0;                                                                              \
    }

SMOKE(f64, double, , rm_nufft_complex, rm_nufft_complex_variance, rm_nufft_polar_value)
SMOKE(f32, float, _f32, rm_nufft_complex_f32, rm_nufft_complex_variance_f32, rm_nufft_polar_value_f32)

NULL_SMOKE(f64, double, , rm_nufft_complex)
NULL_SMOKE(f32, float, _f32, rm_nufft_complex_f32)

int main(void)
{
    if (smoke_f64() != 0 || smoke_f32() != 0 || null_smoke_f64() != 0 || null_smoke_f32() != 0) {
        (void)printf("smoke failed\n");
        return 1;
    }
    (void)printf("smoke ok\n");
    return 0;
}
