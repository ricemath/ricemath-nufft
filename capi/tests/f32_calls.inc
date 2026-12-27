/* The replay of every `_f32` function of the header, included by example.c.
   It prints nothing; it returns 0 when each call gives RM_NUFFT_OK. */
#define F32_CAP 4096

static int f32_status(int32_t status)
{
    return status == RM_NUFFT_OK ? 0 : 1;
}

static int f32_replay(void)
{
    static rm_nufft_complex_f32 scratch[F32_CAP];
    static rm_nufft_complex_f32 out[64];
    static rm_nufft_complex_f32 out2[64];
    static rm_nufft_complex_variance_f32 var[64];
    static size_t order[8];
    const float pts[3] = {0.25f, 0.5f, -0.5f};
    const float tg[3] = {1.0f, 0.0f, 2.0f};
    const float zero[3] = {0.0f, 0.0f, 0.0f};
    const rm_nufft_complex_f32 one = {1.0f, 0.0f};
    const rm_nufft_complex_f32 ones[8] = {{1.0f, 0.0f}, {1.0f, 0.0f}, {1.0f, 0.0f}, {1.0f, 0.0f},
                                          {1.0f, 0.0f}, {1.0f, 0.0f}, {1.0f, 0.0f}, {1.0f, 0.0f}};
    const rm_nufft_complex_f32 sd = {0.1f, 0.1f};
    const size_t shape[3] = {2, 2, 2};
    const float eps = 1e-4f;
    const rm_nufft_complex_variance_f32 cv = {0.01f, 0.01f, 0.0f};
    rm_nufft_polar_value_f32 polar;
    rm_nufft_error e = {0};
    size_t len = 0;
    int bad = 0;

    bad |= f32_status(rm_nufft_nudft1_direct_f32(pts, 1, &one, 1, 1, out, 3, &e));
    bad |= f32_status(rm_nufft_nudft2_direct_f32(pts, 1, ones, 3, 1, out, 1, &e));
    bad |= f32_status(
        rm_nufft_nudft1_direct_u_f32(pts, 1, &one, 1, &sd, 1, zero, 1, 1, out, 3, var, 3, &e));
    bad |= f32_status(rm_nufft_scratch_len_f32(3, eps, &len, &e));
    if (len > F32_CAP) {
        return 1;
    }
    bad |= f32_status(rm_nufft_nufft1_f32(pts, 1, &one, 1, 1, eps, out, 3, scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft2_f32(pts, 1, ones, 3, 1, eps, out, 1, scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft1_u_f32(pts, 1, &one, 1, &sd, 1, zero, 1, 1, eps, out, 3, var,
                                            3, scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft2_u_f32(pts, 1, ones, 3, &sd, 1, zero, 1, 1, eps, out, 1, var,
                                            1, scratch, len, &e));
    bad |= f32_status(rm_nufft_grid_scratch_len_2d_f32(shape, eps, &len, &e));
    if (len > F32_CAP) {
        return 1;
    }
    bad |= f32_status(
        rm_nufft_nufft1_2d_f32(pts, 1, &one, 1, shape, 1, eps, out, 4, scratch, len, &e));
    bad |= f32_status(
        rm_nufft_nufft2_2d_f32(pts, 1, ones, 4, shape, 1, eps, out, 1, scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft1_2d_u_f32(pts, 1, &one, 1, &sd, 1, zero, 1, shape, 1, eps, out,
                                               4, var, 4, scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft2_2d_u_f32(pts, 1, ones, 4, &sd, 1, zero, 1, shape, 1, eps, out,
                                               1, var, 1, scratch, len, &e));
    bad |= f32_status(rm_nufft_grid_scratch_len_3d_f32(shape, eps, &len, &e));
    if (len > F32_CAP) {
        return 1;
    }
    bad |= f32_status(
        rm_nufft_nufft1_3d_f32(pts, 1, &one, 1, shape, 1, eps, out, 8, scratch, len, &e));
    bad |= f32_status(
        rm_nufft_nufft2_3d_f32(pts, 1, ones, 8, shape, 1, eps, out, 1, scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft1_3d_u_f32(pts, 1, &one, 1, &sd, 1, zero, 1, shape, 1, eps, out,
                                               8, var, 8, scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft2_3d_u_f32(pts, 1, ones, 8, &sd, 1, zero, 1, shape, 1, eps, out,
                                               1, var, 1, scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft3_scratch_len_1d_f32(pts, 1, tg, 3, eps, &len, &e));
    if (len > F32_CAP) {
        return 1;
    }
    bad |= f32_status(
        rm_nufft_nufft3_1d_f32(pts, 1, &one, 1, tg, 3, 1, eps, out, 3, scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft3_1d_u_f32(pts, 1, &one, 1, &sd, 1, zero, 1, tg, 3, 1, eps,
                                               out, 3, var, 3, scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft3_scratch_len_2d_f32(pts, 1, tg, 1, eps, &len, &e));
    if (len > F32_CAP) {
        return 1;
    }
    bad |= f32_status(
        rm_nufft_nufft3_2d_f32(pts, 1, &one, 1, tg, 1, 1, eps, out, 1, scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft3_2d_u_f32(pts, 1, &one, 1, &sd, 1, zero, 1, tg, 1, 1, eps,
                                               out, 1, var, 1, scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft3_scratch_len_3d_f32(pts, 1, tg, 1, eps, &len, &e));
    if (len > F32_CAP) {
        return 1;
    }
    bad |= f32_status(
        rm_nufft_nufft3_3d_f32(pts, 1, &one, 1, tg, 1, 1, eps, out, 1, scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft3_3d_u_f32(pts, 1, &one, 1, &sd, 1, zero, 1, tg, 1, 1, eps,
                                               out, 1, var, 1, scratch, len, &e));
    bad |= f32_status(rm_nufft_scratch_len_f32(3, eps, &len, &e));
    bad |= f32_status(rm_nufft_nufft1_batch_f32(pts, 1, ones, 2, 2, 1, eps, 0, out2, 6, order, 8,
                                                scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft2_batch_f32(pts, 1, ones, 6, 2, 1, eps, 1, out2, 2, order, 8,
                                                scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft1_batch_u_f32(pts, 1, ones, 2, &sd, 1, zero, 1, 2, 1, eps, 0,
                                                  out2, 6, var, 3, order, 8, scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft2_batch_u_f32(pts, 1, ones, 6, &sd, 1, zero, 1, 2, 1, eps, 0,
                                                  out2, 2, var, 1, order, 8, scratch, len, &e));
    bad |= f32_status(rm_nufft_polar_f32(one, cv, &polar, &e));
    return bad;
}
