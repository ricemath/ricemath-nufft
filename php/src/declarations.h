typedef struct rm_nufft_error {
    int32_t kind;
    char name[32];
    char reason[64];
    uint64_t expected;
    uint64_t found;
} rm_nufft_error;

typedef struct rm_nufft_complex {
    double re;
    double im;
} rm_nufft_complex;

typedef struct rm_nufft_complex_variance {
    double re;
    double im;
    double covariance;
} rm_nufft_complex_variance;

typedef struct rm_nufft_polar_value {
    double amplitude;
    double amplitude_std_dev;
    double phase;
    double phase_std_dev;
} rm_nufft_polar_value;

typedef struct rm_nufft_complex_f32 {
    float re;
    float im;
} rm_nufft_complex_f32;

typedef struct rm_nufft_complex_variance_f32 {
    float re;
    float im;
    float covariance;
} rm_nufft_complex_variance_f32;

typedef struct rm_nufft_polar_value_f32 {
    float amplitude;
    float amplitude_std_dev;
    float phase;
    float phase_std_dev;
} rm_nufft_polar_value_f32;

typedef struct rm_ratio {
    int64_t num;
    int64_t den;
} rm_ratio;

int32_t rm_nufft_nudft1_direct(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *strengths,
    size_t n_strengths,
    int32_t sign_flag,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_error *error);

int32_t rm_nufft_nudft1_direct_u(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *strengths,
    size_t n_strengths,
    const rm_nufft_complex *std_strengths,
    size_t n_std_strengths,
    const double *std_points,
    size_t n_std_points,
    int32_t sign_flag,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex_variance *variance,
    size_t n_variance,
    rm_nufft_error *error);

int32_t rm_nufft_nudft2_direct(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *modes,
    size_t n_modes,
    int32_t sign_flag,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_error *error);

int32_t rm_nufft_scratch_len(
    size_t n,
    double eps,
    size_t *out_len,
    rm_nufft_error *error);

int32_t rm_nufft_nufft1(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *strengths,
    size_t n_strengths,
    int32_t sign_flag,
    double eps,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft2(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *modes,
    size_t n_modes,
    int32_t sign_flag,
    double eps,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft1_u(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *strengths,
    size_t n_strengths,
    const rm_nufft_complex *std_strengths,
    size_t n_std_strengths,
    const double *std_points,
    size_t n_std_points,
    int32_t sign_flag,
    double eps,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex_variance *variance,
    size_t n_variance,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft2_u(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *modes,
    size_t n_modes,
    const rm_nufft_complex *std_strengths,
    size_t n_std_strengths,
    const double *std_points,
    size_t n_std_points,
    int32_t sign_flag,
    double eps,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex_variance *variance,
    size_t n_variance,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_polar(
    rm_nufft_complex value,
    rm_nufft_complex_variance variance,
    rm_nufft_polar_value *out,
    rm_nufft_error *error);

int32_t rm_nufft_nudft1_direct_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *strengths,
    size_t n_strengths,
    int32_t sign_flag,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_error *error);

int32_t rm_nufft_nudft1_direct_u_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *strengths,
    size_t n_strengths,
    const rm_nufft_complex_f32 *std_strengths,
    size_t n_std_strengths,
    const float *std_points,
    size_t n_std_points,
    int32_t sign_flag,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_variance_f32 *variance,
    size_t n_variance,
    rm_nufft_error *error);

int32_t rm_nufft_nudft2_direct_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *modes,
    size_t n_modes,
    int32_t sign_flag,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_error *error);

int32_t rm_nufft_scratch_len_f32(
    size_t n,
    float eps,
    size_t *out_len,
    rm_nufft_error *error);

int32_t rm_nufft_nufft1_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *strengths,
    size_t n_strengths,
    int32_t sign_flag,
    float eps,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft2_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *modes,
    size_t n_modes,
    int32_t sign_flag,
    float eps,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft1_u_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *strengths,
    size_t n_strengths,
    const rm_nufft_complex_f32 *std_strengths,
    size_t n_std_strengths,
    const float *std_points,
    size_t n_std_points,
    int32_t sign_flag,
    float eps,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_variance_f32 *variance,
    size_t n_variance,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft2_u_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *modes,
    size_t n_modes,
    const rm_nufft_complex_f32 *std_strengths,
    size_t n_std_strengths,
    const float *std_points,
    size_t n_std_points,
    int32_t sign_flag,
    float eps,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_variance_f32 *variance,
    size_t n_variance,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_polar_f32(
    rm_nufft_complex_f32 value,
    rm_nufft_complex_variance_f32 variance,
    rm_nufft_polar_value_f32 *out,
    rm_nufft_error *error);

int32_t rm_nufft_grid_scratch_len_2d(
    const size_t *shape,
    double eps,
    size_t *out_len,
    rm_nufft_error *error);

int32_t rm_nufft_nufft1_2d(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *strengths,
    size_t n_strengths,
    const size_t *shape,
    int32_t sign_flag,
    double eps,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft2_2d(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *modes,
    size_t n_modes,
    const size_t *shape,
    int32_t sign_flag,
    double eps,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft1_2d_u(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *strengths,
    size_t n_strengths,
    const rm_nufft_complex *std_strengths,
    size_t n_std_strengths,
    const double *std_points,
    size_t n_std_points,
    const size_t *shape,
    int32_t sign_flag,
    double eps,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex_variance *variance,
    size_t n_variance,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft2_2d_u(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *modes,
    size_t n_modes,
    const rm_nufft_complex *std_strengths,
    size_t n_std_strengths,
    const double *std_points,
    size_t n_std_points,
    const size_t *shape,
    int32_t sign_flag,
    double eps,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex_variance *variance,
    size_t n_variance,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_grid_scratch_len_2d_f32(
    const size_t *shape,
    float eps,
    size_t *out_len,
    rm_nufft_error *error);

int32_t rm_nufft_nufft1_2d_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *strengths,
    size_t n_strengths,
    const size_t *shape,
    int32_t sign_flag,
    float eps,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft2_2d_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *modes,
    size_t n_modes,
    const size_t *shape,
    int32_t sign_flag,
    float eps,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft1_2d_u_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *strengths,
    size_t n_strengths,
    const rm_nufft_complex_f32 *std_strengths,
    size_t n_std_strengths,
    const float *std_points,
    size_t n_std_points,
    const size_t *shape,
    int32_t sign_flag,
    float eps,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_variance_f32 *variance,
    size_t n_variance,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft2_2d_u_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *modes,
    size_t n_modes,
    const rm_nufft_complex_f32 *std_strengths,
    size_t n_std_strengths,
    const float *std_points,
    size_t n_std_points,
    const size_t *shape,
    int32_t sign_flag,
    float eps,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_variance_f32 *variance,
    size_t n_variance,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_grid_scratch_len_3d(
    const size_t *shape,
    double eps,
    size_t *out_len,
    rm_nufft_error *error);

int32_t rm_nufft_nufft1_3d(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *strengths,
    size_t n_strengths,
    const size_t *shape,
    int32_t sign_flag,
    double eps,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft2_3d(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *modes,
    size_t n_modes,
    const size_t *shape,
    int32_t sign_flag,
    double eps,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft1_3d_u(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *strengths,
    size_t n_strengths,
    const rm_nufft_complex *std_strengths,
    size_t n_std_strengths,
    const double *std_points,
    size_t n_std_points,
    const size_t *shape,
    int32_t sign_flag,
    double eps,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex_variance *variance,
    size_t n_variance,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft2_3d_u(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *modes,
    size_t n_modes,
    const rm_nufft_complex *std_strengths,
    size_t n_std_strengths,
    const double *std_points,
    size_t n_std_points,
    const size_t *shape,
    int32_t sign_flag,
    double eps,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex_variance *variance,
    size_t n_variance,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_grid_scratch_len_3d_f32(
    const size_t *shape,
    float eps,
    size_t *out_len,
    rm_nufft_error *error);

int32_t rm_nufft_nufft1_3d_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *strengths,
    size_t n_strengths,
    const size_t *shape,
    int32_t sign_flag,
    float eps,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft2_3d_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *modes,
    size_t n_modes,
    const size_t *shape,
    int32_t sign_flag,
    float eps,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft1_3d_u_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *strengths,
    size_t n_strengths,
    const rm_nufft_complex_f32 *std_strengths,
    size_t n_std_strengths,
    const float *std_points,
    size_t n_std_points,
    const size_t *shape,
    int32_t sign_flag,
    float eps,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_variance_f32 *variance,
    size_t n_variance,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft2_3d_u_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *modes,
    size_t n_modes,
    const rm_nufft_complex_f32 *std_strengths,
    size_t n_std_strengths,
    const float *std_points,
    size_t n_std_points,
    const size_t *shape,
    int32_t sign_flag,
    float eps,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_variance_f32 *variance,
    size_t n_variance,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft3_scratch_len_1d(
    const double *points,
    size_t n_points,
    const double *targets,
    size_t n_targets,
    double eps,
    size_t *out_len,
    rm_nufft_error *error);

int32_t rm_nufft_nufft3_1d(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *strengths,
    size_t n_strengths,
    const double *targets,
    size_t n_targets,
    int32_t sign_flag,
    double eps,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft3_1d_u(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *strengths,
    size_t n_strengths,
    const rm_nufft_complex *std_strengths,
    size_t n_std_strengths,
    const double *std_points,
    size_t n_std_points,
    const double *targets,
    size_t n_targets,
    int32_t sign_flag,
    double eps,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex_variance *variance,
    size_t n_variance,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft3_scratch_len_1d_f32(
    const float *points,
    size_t n_points,
    const float *targets,
    size_t n_targets,
    float eps,
    size_t *out_len,
    rm_nufft_error *error);

int32_t rm_nufft_nufft3_1d_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *strengths,
    size_t n_strengths,
    const float *targets,
    size_t n_targets,
    int32_t sign_flag,
    float eps,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft3_1d_u_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *strengths,
    size_t n_strengths,
    const rm_nufft_complex_f32 *std_strengths,
    size_t n_std_strengths,
    const float *std_points,
    size_t n_std_points,
    const float *targets,
    size_t n_targets,
    int32_t sign_flag,
    float eps,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_variance_f32 *variance,
    size_t n_variance,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft3_scratch_len_2d(
    const double *points,
    size_t n_points,
    const double *targets,
    size_t n_targets,
    double eps,
    size_t *out_len,
    rm_nufft_error *error);

int32_t rm_nufft_nufft3_2d(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *strengths,
    size_t n_strengths,
    const double *targets,
    size_t n_targets,
    int32_t sign_flag,
    double eps,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft3_2d_u(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *strengths,
    size_t n_strengths,
    const rm_nufft_complex *std_strengths,
    size_t n_std_strengths,
    const double *std_points,
    size_t n_std_points,
    const double *targets,
    size_t n_targets,
    int32_t sign_flag,
    double eps,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex_variance *variance,
    size_t n_variance,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft3_scratch_len_2d_f32(
    const float *points,
    size_t n_points,
    const float *targets,
    size_t n_targets,
    float eps,
    size_t *out_len,
    rm_nufft_error *error);

int32_t rm_nufft_nufft3_2d_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *strengths,
    size_t n_strengths,
    const float *targets,
    size_t n_targets,
    int32_t sign_flag,
    float eps,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft3_2d_u_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *strengths,
    size_t n_strengths,
    const rm_nufft_complex_f32 *std_strengths,
    size_t n_std_strengths,
    const float *std_points,
    size_t n_std_points,
    const float *targets,
    size_t n_targets,
    int32_t sign_flag,
    float eps,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_variance_f32 *variance,
    size_t n_variance,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft3_scratch_len_3d(
    const double *points,
    size_t n_points,
    const double *targets,
    size_t n_targets,
    double eps,
    size_t *out_len,
    rm_nufft_error *error);

int32_t rm_nufft_nufft3_3d(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *strengths,
    size_t n_strengths,
    const double *targets,
    size_t n_targets,
    int32_t sign_flag,
    double eps,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft3_3d_u(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *strengths,
    size_t n_strengths,
    const rm_nufft_complex *std_strengths,
    size_t n_std_strengths,
    const double *std_points,
    size_t n_std_points,
    const double *targets,
    size_t n_targets,
    int32_t sign_flag,
    double eps,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex_variance *variance,
    size_t n_variance,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft3_scratch_len_3d_f32(
    const float *points,
    size_t n_points,
    const float *targets,
    size_t n_targets,
    float eps,
    size_t *out_len,
    rm_nufft_error *error);

int32_t rm_nufft_nufft3_3d_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *strengths,
    size_t n_strengths,
    const float *targets,
    size_t n_targets,
    int32_t sign_flag,
    float eps,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft3_3d_u_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *strengths,
    size_t n_strengths,
    const rm_nufft_complex_f32 *std_strengths,
    size_t n_std_strengths,
    const float *std_points,
    size_t n_std_points,
    const float *targets,
    size_t n_targets,
    int32_t sign_flag,
    float eps,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_variance_f32 *variance,
    size_t n_variance,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft1_batch(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *strengths,
    size_t n_strengths,
    size_t count,
    int32_t sign_flag,
    double eps,
    int32_t mode_order,
    rm_nufft_complex *out,
    size_t n_out,
    size_t *order_buf,
    size_t n_order,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft2_batch(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *modes,
    size_t n_modes,
    size_t count,
    int32_t sign_flag,
    double eps,
    int32_t mode_order,
    rm_nufft_complex *out,
    size_t n_out,
    size_t *order_buf,
    size_t n_order,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft1_batch_u(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *strengths,
    size_t n_strengths,
    const rm_nufft_complex *std_strengths,
    size_t n_std_strengths,
    const double *std_points,
    size_t n_std_points,
    size_t count,
    int32_t sign_flag,
    double eps,
    int32_t mode_order,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex_variance *variance,
    size_t n_variance,
    size_t *order_buf,
    size_t n_order,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft2_batch_u(
    const double *points,
    size_t n_points,
    const rm_nufft_complex *modes,
    size_t n_modes,
    const rm_nufft_complex *std_strengths,
    size_t n_std_strengths,
    const double *std_points,
    size_t n_std_points,
    size_t count,
    int32_t sign_flag,
    double eps,
    int32_t mode_order,
    rm_nufft_complex *out,
    size_t n_out,
    rm_nufft_complex_variance *variance,
    size_t n_variance,
    size_t *order_buf,
    size_t n_order,
    rm_nufft_complex *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft1_batch_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *strengths,
    size_t n_strengths,
    size_t count,
    int32_t sign_flag,
    float eps,
    int32_t mode_order,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    size_t *order_buf,
    size_t n_order,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft2_batch_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *modes,
    size_t n_modes,
    size_t count,
    int32_t sign_flag,
    float eps,
    int32_t mode_order,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    size_t *order_buf,
    size_t n_order,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft1_batch_u_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *strengths,
    size_t n_strengths,
    const rm_nufft_complex_f32 *std_strengths,
    size_t n_std_strengths,
    const float *std_points,
    size_t n_std_points,
    size_t count,
    int32_t sign_flag,
    float eps,
    int32_t mode_order,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_variance_f32 *variance,
    size_t n_variance,
    size_t *order_buf,
    size_t n_order,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_nufft2_batch_u_f32(
    const float *points,
    size_t n_points,
    const rm_nufft_complex_f32 *modes,
    size_t n_modes,
    const rm_nufft_complex_f32 *std_strengths,
    size_t n_std_strengths,
    const float *std_points,
    size_t n_std_points,
    size_t count,
    int32_t sign_flag,
    float eps,
    int32_t mode_order,
    rm_nufft_complex_f32 *out,
    size_t n_out,
    rm_nufft_complex_variance_f32 *variance,
    size_t n_variance,
    size_t *order_buf,
    size_t n_order,
    rm_nufft_complex_f32 *scratch,
    size_t n_scratch,
    rm_nufft_error *error);

int32_t rm_nufft_scratch_len_ratio(
    size_t n,
    rm_ratio eps,
    rm_ratio *out_len,
    rm_nufft_error *error);

int32_t rm_nufft_scratch_len_i64(
    size_t n,
    int64_t eps,
    rm_ratio *out_len,
    rm_nufft_error *error);
