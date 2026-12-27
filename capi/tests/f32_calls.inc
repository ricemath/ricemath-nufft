/* The replay of every `_f32` function of the header, included by example.c.
   It prints nothing; it returns 0 when each call gives RM_NUFFT_OK. */
#define F32_CAP 1048576

static int f32_status(int32_t status)
{
    return status == RM_NUFFT_OK ? 0 : 1;
}

static rm_nufft_complex_f32 f32_scratch[F32_CAP];
static rm_nufft_complex_f32 f32_out[64];
static rm_nufft_complex_f32 f32_out2[64];
static rm_nufft_complex_variance_f32 f32_var[64];
static size_t f32_order[8];
static const float f32_pts[3] = {0.25f, 0.5f, -0.5f};
static const float f32_tg[3] = {1.0f, 0.0f, 2.0f};
static const float f32_zero[3] = {0.0f, 0.0f, 0.0f};
static const rm_nufft_complex_f32 f32_one = {1.0f, 0.0f};
static const rm_nufft_complex_f32 f32_ones[8] = {{1.0f, 0.0f}, {1.0f, 0.0f}, {1.0f, 0.0f}, {1.0f, 0.0f},
                                      {1.0f, 0.0f}, {1.0f, 0.0f}, {1.0f, 0.0f}, {1.0f, 0.0f}};
static const rm_nufft_complex_f32 f32_sd = {0.1f, 0.1f};
static const size_t f32_shape[3] = {2, 2, 2};
static const float f32_eps = 1e-4f;
static const rm_nufft_complex_variance_f32 f32_cv = {0.01f, 0.01f, 0.0f};

static int f32_part1(void)
{
    rm_nufft_error e = {0};
    size_t len = 0;
    int bad = 0;


    bad |= f32_status(rm_nufft_nudft1_direct_f32(f32_pts, 1, &f32_one, 1, 1, f32_out, 3, &e));
    bad |= f32_status(rm_nufft_nudft2_direct_f32(f32_pts, 1, f32_ones, 3, 1, f32_out, 1, &e));
    bad |= f32_status(
        rm_nufft_nudft1_direct_u_f32(f32_pts, 1, &f32_one, 1, &f32_sd, 1, f32_zero, 1, 1, f32_out, 3, f32_var, 3, &e));
    bad |= f32_status(rm_nufft_scratch_len_f32(3, f32_eps, &len, &e));
    if (len > F32_CAP) {
        return 1;
    }
    bad |= f32_status(rm_nufft_nufft1_f32(f32_pts, 1, &f32_one, 1, 1, f32_eps, f32_out, 3, f32_scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft2_f32(f32_pts, 1, f32_ones, 3, 1, f32_eps, f32_out, 1, f32_scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft1_u_f32(f32_pts, 1, &f32_one, 1, &f32_sd, 1, f32_zero, 1, 1, f32_eps, f32_out, 3, f32_var,
                                            3, f32_scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft2_u_f32(f32_pts, 1, f32_ones, 3, &f32_sd, 1, f32_zero, 1, 1, f32_eps, f32_out, 1, f32_var,
                                            1, f32_scratch, len, &e));
    bad |= f32_status(rm_nufft_grid_scratch_len_2d_f32(f32_shape, f32_eps, &len, &e));
    if (len > F32_CAP) {
        return 1;
    }
    bad |= f32_status(
        rm_nufft_nufft1_2d_f32(f32_pts, 1, &f32_one, 1, f32_shape, 1, f32_eps, f32_out, 4, f32_scratch, len, &e));
    bad |= f32_status(
        rm_nufft_nufft2_2d_f32(f32_pts, 1, f32_ones, 4, f32_shape, 1, f32_eps, f32_out, 1, f32_scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft1_2d_u_f32(f32_pts, 1, &f32_one, 1, &f32_sd, 1, f32_zero, 1, f32_shape, 1, f32_eps, f32_out,
                                               4, f32_var, 4, f32_scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft2_2d_u_f32(f32_pts, 1, f32_ones, 4, &f32_sd, 1, f32_zero, 1, f32_shape, 1, f32_eps, f32_out,
                                               1, f32_var, 1, f32_scratch, len, &e));
    bad |= f32_status(rm_nufft_grid_scratch_len_3d_f32(f32_shape, f32_eps, &len, &e));
    if (len > F32_CAP) {
        return 1;
    }
    bad |= f32_status(
        rm_nufft_nufft1_3d_f32(f32_pts, 1, &f32_one, 1, f32_shape, 1, f32_eps, f32_out, 8, f32_scratch, len, &e));
    bad |= f32_status(
        rm_nufft_nufft2_3d_f32(f32_pts, 1, f32_ones, 8, f32_shape, 1, f32_eps, f32_out, 1, f32_scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft1_3d_u_f32(f32_pts, 1, &f32_one, 1, &f32_sd, 1, f32_zero, 1, f32_shape, 1, f32_eps, f32_out,
                                               8, f32_var, 8, f32_scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft2_3d_u_f32(f32_pts, 1, f32_ones, 8, &f32_sd, 1, f32_zero, 1, f32_shape, 1, f32_eps, f32_out,
                                               1, f32_var, 1, f32_scratch, len, &e));
    return bad;
}

static int f32_part2(void)
{
    rm_nufft_polar_value_f32 polar;
    rm_nufft_error e = {0};
    size_t len = 0;
    int bad = 0;

    bad |= f32_status(rm_nufft_nufft3_scratch_len_1d_f32(f32_pts, 1, f32_tg, 3, f32_eps, &len, &e));
    if (len > F32_CAP) {
        return 1;
    }
    bad |= f32_status(
        rm_nufft_nufft3_1d_f32(f32_pts, 1, &f32_one, 1, f32_tg, 3, 1, f32_eps, f32_out, 3, f32_scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft3_1d_u_f32(f32_pts, 1, &f32_one, 1, &f32_sd, 1, f32_zero, 1, f32_tg, 3, 1, f32_eps,
                                               f32_out, 3, f32_var, 3, f32_scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft3_scratch_len_2d_f32(f32_pts, 1, f32_tg, 1, f32_eps, &len, &e));
    if (len > F32_CAP) {
        return 1;
    }
    bad |= f32_status(
        rm_nufft_nufft3_2d_f32(f32_pts, 1, &f32_one, 1, f32_tg, 1, 1, f32_eps, f32_out, 1, f32_scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft3_2d_u_f32(f32_pts, 1, &f32_one, 1, &f32_sd, 1, f32_zero, 1, f32_tg, 1, 1, f32_eps,
                                               f32_out, 1, f32_var, 1, f32_scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft3_scratch_len_3d_f32(f32_pts, 1, f32_tg, 1, f32_eps, &len, &e));
    if (len > F32_CAP) {
        return 1;
    }
    bad |= f32_status(
        rm_nufft_nufft3_3d_f32(f32_pts, 1, &f32_one, 1, f32_tg, 1, 1, f32_eps, f32_out, 1, f32_scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft3_3d_u_f32(f32_pts, 1, &f32_one, 1, &f32_sd, 1, f32_zero, 1, f32_tg, 1, 1, f32_eps,
                                               f32_out, 1, f32_var, 1, f32_scratch, len, &e));
    bad |= f32_status(rm_nufft_scratch_len_f32(3, f32_eps, &len, &e));
    bad |= f32_status(rm_nufft_nufft1_batch_f32(f32_pts, 1, f32_ones, 2, 2, 1, f32_eps, 0, f32_out2, 6, f32_order, 8,
                                                f32_scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft2_batch_f32(f32_pts, 1, f32_ones, 6, 2, 1, f32_eps, 1, f32_out2, 2, f32_order, 8,
                                                f32_scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft1_batch_u_f32(f32_pts, 1, f32_ones, 2, &f32_sd, 1, f32_zero, 1, 2, 1, f32_eps, 0,
                                                  f32_out2, 6, f32_var, 3, f32_order, 8, f32_scratch, len, &e));
    bad |= f32_status(rm_nufft_nufft2_batch_u_f32(f32_pts, 1, f32_ones, 6, &f32_sd, 1, f32_zero, 1, 2, 1, f32_eps, 0,
                                                  f32_out2, 2, f32_var, 1, f32_order, 8, f32_scratch, len, &e));
    bad |= f32_status(rm_nufft_polar_f32(f32_one, f32_cv, &polar, &e));
    return bad;
}

static int f32_replay(void)
{
    return f32_part1() | f32_part2();
}
