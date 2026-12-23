/* The MEX gateway of ricemath.nufft: one translation unit over the C library.
 * The functions are in the generated table. Inputs are double arrays; the
 * wrapper function ricemath_nufft_call.m converts single input. */
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_nufft.h"

#define RM_MAX_COUNT 9007199254740992.0

typedef void (*rm_glue)(int nrhs, mxArray *plhs[], const mxArray *prhs[]);

typedef struct rm_entry {
    const char *name;
    rm_glue fn;
} rm_entry;

static const char *const rm_kind_names[] = {"ok",          "invalid_input", "length",
                                            "overflow",    "null_pointer",  "internal"};

static void rm_fail(const char *kind, const char *text)
{
    char id[64];
    (void)snprintf(id, sizeof id, "ricemath:nufft:%s", kind);
    mexErrMsgIdAndTxt(id, "%s", text);
}

static void rm_check(int32_t status, const rm_nufft_error *error)
{
    char text[256];
    const char *kind = "internal";
    if (status == RM_NUFFT_OK) {
        return;
    }
    if (status > 0 && status <= RM_NUFFT_INTERNAL) {
        kind = rm_kind_names[status];
    }
    if (status == RM_NUFFT_LENGTH) {
        (void)snprintf(text, sizeof text, "%s: %s (expected %llu, found %llu)", error->name,
                       error->reason, (unsigned long long)error->expected,
                       (unsigned long long)error->found);
    } else {
        (void)snprintf(text, sizeof text, "%s: %s", error->name, error->reason);
    }
    rm_fail(kind, text);
}

static void rm_expect_args(int nrhs, int want)
{
    if (nrhs - 1 != want) {
        char text[96];
        (void)snprintf(text, sizeof text, "expected %d arguments, found %d", want, nrhs - 1);
        rm_fail("invalid_input", text);
    }
}

static void rm_need_real(const mxArray *a, const char *what)
{
    if (a == NULL || !mxIsDouble(a) || mxIsComplex(a)) {
        char text[96];
        (void)snprintf(text, sizeof text, "%s: a real double array is needed", what);
        rm_fail("invalid_input", text);
    }
}

static double rm_scalar_in(const mxArray *a, const char *what)
{
    rm_need_real(a, what);
    if (mxGetNumberOfElements(a) != 1) {
        char text[96];
        (void)snprintf(text, sizeof text, "%s: a scalar is needed", what);
        rm_fail("invalid_input", text);
    }
    return mxGetPr(a)[0];
}

static size_t rm_count_in(const mxArray *a, const char *what)
{
    const double v = rm_scalar_in(a, what);
    if (!(v >= 0.0 && v < RM_MAX_COUNT) || v != (double)(size_t)v) {
        char text[96];
        (void)snprintf(text, sizeof text, "%s: a count (integer, 0 or more) is needed", what);
        rm_fail("invalid_input", text);
    }
    return (size_t)v;
}

static int32_t rm_flag_in(const mxArray *a, const char *what)
{
    const double v = rm_scalar_in(a, what);
    if (v != 0.0 && v != 1.0) {
        char text[96];
        (void)snprintf(text, sizeof text, "%s: 0 or 1 is needed", what);
        rm_fail("invalid_input", text);
    }
    return (int32_t)v;
}

static void *rm_alloc(size_t n, size_t item)
{
    if (item != 0 && n > SIZE_MAX / item) {
        rm_fail("overflow", "out: the buffer is too large");
    }
    return mxCalloc(n, item);
}

static size_t rm_mul(size_t a, size_t b)
{
    if (a != 0 && b > SIZE_MAX / a) {
        rm_fail("overflow", "out: the buffer is too large");
    }
    return a * b;
}

static size_t rm_prod(const size_t *shape, int dims)
{
    size_t total = 1;
    int k;
    for (k = 0; k < dims; k++) {
        if (shape[k] != 0 && total > SIZE_MAX / shape[k]) {
            rm_fail("overflow", "shape: the grid is too large");
        }
        total *= shape[k];
    }
    return total;
}

static size_t *rm_shape_in(const mxArray *a, int dims, const char *what)
{
    size_t *shape;
    int k;
    rm_need_real(a, what);
    if (mxGetNumberOfElements(a) != (size_t)dims) {
        rm_fail("invalid_input", "shape: one item for each axis is needed");
    }
    shape = rm_alloc((size_t)dims, sizeof(size_t));
    for (k = 0; k < dims; k++) {
        const double v = mxGetPr(a)[k];
        if (!(v >= 0.0 && v < RM_MAX_COUNT) || v != (double)(size_t)v) {
            rm_fail("invalid_input", "shape: integers, 0 or more, are needed");
        }
        shape[k] = (size_t)v;
    }
    return shape;
}

/* Real rows of `cols` values: MATLAB column order in, C row order out. */
static void *rm_real_in(const mxArray *a, int cols, int f32, size_t *rows, const char *what)
{
    size_t total;
    size_t r;
    size_t c;
    size_t n;
    const double *src;
    void *buf;
    rm_need_real(a, what);
    total = mxGetNumberOfElements(a);
    n = total / (size_t)cols;
    if (total % (size_t)cols != 0 || (cols > 1 && mxGetN(a) != (size_t)cols)) {
        rm_fail("invalid_input", "points: the array needs one column for each axis");
    }
    src = mxGetPr(a);
    buf = rm_alloc(total, f32 ? sizeof(float) : sizeof(double));
    for (r = 0; r < n; r++) {
        for (c = 0; c < (size_t)cols; c++) {
            const double v = src[r + c * n];
            if (f32) {
                ((float *)buf)[r * (size_t)cols + c] = (float)v;
            } else {
                ((double *)buf)[r * (size_t)cols + c] = v;
            }
        }
    }
    *rows = n;
    return buf;
}

static void *rm_complex_in(const mxArray *a, int f32, size_t *n, const char *what)
{
    size_t k;
    const double *re;
    const double *im;
    void *buf;
    if (a == NULL || !mxIsDouble(a)) {
        rm_fail("invalid_input", "a complex or real double array is needed");
    }
    *n = mxGetNumberOfElements(a);
    re = mxGetPr(a);
    im = mxGetPi(a);
    buf = rm_alloc(*n, f32 ? sizeof(rm_nufft_complex_f32) : sizeof(rm_nufft_complex));
    for (k = 0; k < *n; k++) {
        const double vi = im != NULL ? im[k] : 0.0;
        if (f32) {
            ((rm_nufft_complex_f32 *)buf)[k].re = (float)re[k];
            ((rm_nufft_complex_f32 *)buf)[k].im = (float)vi;
        } else {
            ((rm_nufft_complex *)buf)[k].re = re[k];
            ((rm_nufft_complex *)buf)[k].im = vi;
        }
    }
    (void)what;
    return buf;
}

static mxArray *rm_complex_out(const void *buf, size_t n, int f32)
{
    mxArray *a = mxCreateDoubleMatrix((mwSize)n, 1, mxCOMPLEX);
    double *re = mxGetPr(a);
    double *im = mxGetPi(a);
    size_t k;
    for (k = 0; k < n; k++) {
        if (f32) {
            re[k] = (double)((const rm_nufft_complex_f32 *)buf)[k].re;
            im[k] = (double)((const rm_nufft_complex_f32 *)buf)[k].im;
        } else {
            re[k] = ((const rm_nufft_complex *)buf)[k].re;
            im[k] = ((const rm_nufft_complex *)buf)[k].im;
        }
    }
    return a;
}

static mxArray *rm_variance_out(const void *buf, size_t n, int f32)
{
    static const char *names[3] = {"re", "im", "covariance"};
    mxArray *s = mxCreateStructMatrix(1, 1, 3, names);
    mxArray *field[3];
    size_t k;
    int j;
    for (j = 0; j < 3; j++) {
        field[j] = mxCreateDoubleMatrix((mwSize)n, 1, mxREAL);
    }
    for (k = 0; k < n; k++) {
        if (f32) {
            const rm_nufft_complex_variance_f32 *v = (const rm_nufft_complex_variance_f32 *)buf;
            mxGetPr(field[0])[k] = (double)v[k].re;
            mxGetPr(field[1])[k] = (double)v[k].im;
            mxGetPr(field[2])[k] = (double)v[k].covariance;
        } else {
            const rm_nufft_complex_variance *v = (const rm_nufft_complex_variance *)buf;
            mxGetPr(field[0])[k] = v[k].re;
            mxGetPr(field[1])[k] = v[k].im;
            mxGetPr(field[2])[k] = v[k].covariance;
        }
    }
    for (j = 0; j < 3; j++) {
        mxSetFieldByNumber(s, 0, j, field[j]);
    }
    return s;
}

/* One element of polar: res gets amplitude, its deviation, phase, its deviation. */
static void rm_polar_one(int f32, const double *in, double *res)
{
    rm_nufft_error error;
    int32_t status;
    (void)memset(&error, 0, sizeof error);
    if (f32) {
        const rm_nufft_complex_f32 v = {(float)in[0], (float)in[1]};
        const rm_nufft_complex_variance_f32 w = {(float)in[2], (float)in[3], (float)in[4]};
        rm_nufft_polar_value_f32 p;
        status = rm_nufft_polar_f32(v, w, &p, &error);
        res[0] = (double)p.amplitude;
        res[1] = (double)p.amplitude_std_dev;
        res[2] = (double)p.phase;
        res[3] = (double)p.phase_std_dev;
    } else {
        const rm_nufft_complex v = {in[0], in[1]};
        const rm_nufft_complex_variance w = {in[2], in[3], in[4]};
        rm_nufft_polar_value p;
        status = rm_nufft_polar(v, w, &p, &error);
        res[0] = p.amplitude;
        res[1] = p.amplitude_std_dev;
        res[2] = p.phase;
        res[3] = p.phase_std_dev;
    }
    rm_check(status, &error);
}

static const mxArray *rm_field(const mxArray *s, const char *name)
{
    const mxArray *f = NULL;
    if (mxIsStruct(s) && mxGetNumberOfElements(s) == 1) {
        f = mxGetField(s, 0, name);
    }
    if (f == NULL || !mxIsDouble(f) || mxIsComplex(f)) {
        rm_fail("invalid_input", "variance: a struct with real fields re, im, covariance");
    }
    return f;
}

static size_t rm_pick(size_t k, size_t n)
{
    return n == 1 ? 0 : k;
}

static void rm_polar_call(const mxArray *const *prhs, mxArray **plhs, int f32)
{
    static const char *names[4] = {"amplitude", "amplitude_std_dev", "phase", "phase_std_dev"};
    const mxArray *src[4];
    const mxArray *variance = prhs[2];
    const mxArray *big;
    mxArray *s = mxCreateStructMatrix(1, 1, 4, names);
    mxArray *field[4];
    size_t n = 1;
    size_t k;
    int j;
    src[0] = prhs[1];
    big = src[0];
    src[1] = rm_field(variance, "re");
    src[2] = rm_field(variance, "im");
    src[3] = rm_field(variance, "covariance");
    if (!mxIsDouble(src[0])) {
        rm_fail("invalid_input", "value: a double array is needed");
    }
    for (j = 0; j < 4; j++) {
        const size_t m = mxGetNumberOfElements(src[j]);
        n = m > n ? m : n;
    }
    for (j = 0; j < 4; j++) {
        const size_t m = mxGetNumberOfElements(src[j]);
        if (m != 1 && m != n) {
            rm_fail("invalid_input", "value and variance: equal sizes or scalars are needed");
        }
        if (m == n) {
            big = src[j];
        }
    }
    for (j = 0; j < 4; j++) {
        field[j] = mxCreateNumericArray(mxGetNumberOfDimensions(big), mxGetDimensions(big),
                                        mxDOUBLE_CLASS, mxREAL);
    }
    for (k = 0; k < n; k++) {
        double in[5];
        double res[4];
        const double *im = mxGetPi(src[0]);
        in[0] = mxGetPr(src[0])[rm_pick(k, mxGetNumberOfElements(src[0]))];
        in[1] = im != NULL ? im[rm_pick(k, mxGetNumberOfElements(src[0]))] : 0.0;
        for (j = 1; j < 4; j++) {
            in[j + 1] = mxGetPr(src[j])[rm_pick(k, mxGetNumberOfElements(src[j]))];
        }
        rm_polar_one(f32, in, res);
        for (j = 0; j < 4; j++) {
            mxGetPr(field[j])[k] = res[j];
        }
    }
    for (j = 0; j < 4; j++) {
        mxSetFieldByNumber(s, 0, j, field[j]);
    }
    plhs[0] = s;
}

#include "ricemath_nufft_mex_table.h"

static mxArray *rm_function_list(void)
{
    const size_t n = sizeof rm_names / sizeof rm_names[0];
    mxArray *cells = mxCreateCellMatrix((mwSize)n, 1);
    size_t k;
    for (k = 0; k < n; k++) {
        mxSetCell(cells, (mwIndex)k, mxCreateString(rm_names[k]));
    }
    return cells;
}

static void rm_dispatch(const char *name, int nrhs, mxArray *plhs[], const mxArray *prhs[])
{
    size_t k;
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(RICEMATH_NUFFT_MEX_VERSION);
        return;
    }
    if (strcmp(name, "functions") == 0) {
        plhs[0] = rm_function_list();
        return;
    }
    for (k = 0; k < sizeof rm_table / sizeof rm_table[0]; k++) {
        if (strcmp(name, rm_table[k].name) == 0) {
            rm_table[k].fn(nrhs, plhs, prhs);
            return;
        }
    }
    rm_fail("invalid_input", "unknown function name");
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char *name;
    (void)nlhs;
    if (nrhs < 1 || !mxIsChar(prhs[0])) {
        rm_fail("invalid_input", "the first argument is a function name");
    }
    name = mxArrayToString(prhs[0]);
    rm_dispatch(name, nrhs, plhs, prhs);
    mxFree(name);
}
