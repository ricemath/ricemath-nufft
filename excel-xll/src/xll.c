/* The XLL: user-defined functions of Excel over the static library of capi/.
 * 64-bit Windows only. The host calls xlAutoOpen; the functions come from udf_list.h.
 * Each function returns a thread-local XLOPER12: a number block (xltypeMulti, no xlbitDLLFree)
 * or an error. An invalid input gives #NUM!, any other fault gives #VALUE!. */
#include <math.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

#include "ricemath_nufft.h"
#include "xll_abi.h"

#define XLL_EXPORT __declspec(dllexport)
#define XLL_STR_MAX 255U
#define XLL_MAX_ITEMS 16777216U
#define XLL_REGISTER_ARGS 10

XLL_EXPORT int xlAutoOpen(void);
XLL_EXPORT int xlAutoClose(void);
XLL_EXPORT XLOPER12 *xlAddInManagerInfo12(XLOPER12 *action);

/* ---- Calls to the host ---- */

static int excel12v(int xlfn, XLOPER12 *res, int count, XLOPER12 **opers)
{
    static xll_callback12 callback = NULL;
    if (callback == NULL) {
        void (*proc)(void) = (void (*)(void))GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
        callback = (xll_callback12)proc;
    }
    if (callback == NULL) {
        return xlretFailed;
    }
    return callback(xlfn, count, opers, res);
}

/* Give a host-owned result back to the host. */
static void release(XLOPER12 *op)
{
    if ((op->xltype & xlbitXLFree) != 0U) {
        XLOPER12 *args[1];
        XLOPER12 ignore;
        args[0] = op;
        memset(&ignore, 0, sizeof ignore);
        (void)excel12v(xlFree, &ignore, 1, args);
    }
}

/* ---- Results ---- */

static _Thread_local XLOPER12 tl_result;
static _Thread_local XLOPER12 *tl_cells = NULL;
static _Thread_local size_t tl_capacity = 0;

static XLOPER12 *result_error(int code)
{
    memset(&tl_result, 0, sizeof tl_result);
    tl_result.xltype = xltypeErr;
    tl_result.val.err = code;
    return &tl_result;
}

/* Start a result of rows x columns numbers. Returns the cells, or NULL when memory is short. */
static XLOPER12 *result_begin(size_t rows, size_t columns)
{
    size_t count = rows * columns;
    if (count > tl_capacity) {
        XLOPER12 *bigger = realloc(tl_cells, count * sizeof *bigger);
        if (bigger == NULL) {
            return NULL;
        }
        tl_cells = bigger;
        tl_capacity = count;
    }
    for (size_t i = 0; i < count; i++) {
        memset(&tl_cells[i], 0, sizeof tl_cells[i]);
        tl_cells[i].xltype = xltypeNum;
    }
    memset(&tl_result, 0, sizeof tl_result);
    tl_result.xltype = xltypeMulti;
    tl_result.val.array.lparray = tl_cells;
    tl_result.val.array.rows = (int32_t)rows;
    tl_result.val.array.columns = (int32_t)columns;
    return tl_cells;
}

static XLOPER12 *finish(int code)
{
    return code == 0 ? &tl_result : result_error(code);
}

static int status_code(int32_t status)
{
    switch (status) {
    case RM_NUFFT_OK:
        return 0;
    case RM_NUFFT_INVALID_INPUT:
    case RM_NUFFT_LENGTH:
    case RM_NUFFT_OVERFLOW:
        return xlerrNum;
    default:
        return xlerrValue;
    }
}

/* ---- Inputs ---- */

/* Copy n numeric cells into a new array. Returns 0 or an error code. */
static int copy_numbers(const XLOPER12 *cells, size_t n, double **out, size_t *count)
{
    double *values = malloc(n * sizeof *values);
    int code = 0;
    if (values == NULL) {
        return xlerrValue;
    }
    for (size_t i = 0; i < n && code == 0; i++) {
        if ((cells[i].xltype & xltypeMask) == xltypeNum) {
            values[i] = cells[i].val.num;
        } else {
            code = xlerrValue;
        }
    }
    if (code == 0) {
        *out = values;
        *count = n;
    } else {
        free(values);
    }
    return code;
}

/* Read a number, a block or a reference as a list of numbers. Returns 0 or an error code. */
static int read_numbers(XLOPER12 *arg, double **out, size_t *count)
{
    XLOPER12 coerced;
    XLOPER12 want;
    XLOPER12 *src = arg;
    XLOPER12 one[1];
    const XLOPER12 *cells = NULL;
    size_t n = 0;
    bool owned = false;
    int code = 0;
    uint32_t type = arg->xltype & xltypeMask;

    *out = NULL;
    *count = 0;
    if (type == xltypeRef || type == xltypeSRef) {
        XLOPER12 *args[2];
        memset(&coerced, 0, sizeof coerced);
        memset(&want, 0, sizeof want);
        want.xltype = xltypeInt;
        want.val.w = xltypeMulti;
        args[0] = arg;
        args[1] = &want;
        if (excel12v(xlCoerce, &coerced, 2, args) != xlretSuccess) {
            return xlerrValue;
        }
        owned = true;
        src = &coerced;
        type = coerced.xltype & xltypeMask;
    }
    if (type == xltypeNum) {
        one[0] = *src;
        cells = one;
        n = 1;
    } else if (type == xltypeMulti && src->val.array.rows > 0 && src->val.array.columns > 0 &&
               src->val.array.lparray != NULL) {
        n = (size_t)src->val.array.rows * (size_t)src->val.array.columns;
        cells = src->val.array.lparray;
        if (n > XLL_MAX_ITEMS) {
            code = xlerrNum;
        }
    } else {
        code = type == xltypeErr ? src->val.err : xlerrValue;
    }
    if (code == 0) {
        code = copy_numbers(cells, n, out, count);
    }
    if (owned) {
        release(&coerced);
    }
    return code;
}

/* A whole number from 0 through XLL_MAX_ITEMS. */
static int to_count(double value, size_t *out)
{
    if (!(value >= 0.0 && value <= (double)XLL_MAX_ITEMS)) {
        return xlerrNum;
    }
    *out = (size_t)value;
    return (double)*out == value ? 0 : xlerrNum;
}

/* The sign argument: -1 or 1. */
static int to_sign(double value, int32_t *flag)
{
    if (value == -1.0) {
        *flag = RM_NUFFT_SIGN_MINUS;
        return 0;
    }
    if (value == 1.0) {
        *flag = RM_NUFFT_SIGN_PLUS;
        return 0;
    }
    return xlerrNum;
}

/* Points and complex strengths, read from two arguments. */
typedef struct {
    double *points;
    size_t n_points;
    rm_nufft_complex *strengths;
    size_t n_strengths;
} samples;

static void samples_free(samples *s)
{
    free(s->points);
    free(s->strengths);
    s->points = NULL;
    s->strengths = NULL;
}

static int samples_read(samples *s, XLOPER12 *points, XLOPER12 *strengths)
{
    double *flat = NULL;
    size_t n = 0;
    int code = read_numbers(points, &s->points, &s->n_points);
    s->strengths = NULL;
    s->n_strengths = 0;
    if (code == 0) {
        code = read_numbers(strengths, &flat, &n);
    }
    if (code == 0 && n % 2U != 0U) {
        code = xlerrValue;
    }
    if (code == 0) {
        s->strengths = malloc((n / 2U) * sizeof *s->strengths);
        if (s->strengths == NULL) {
            code = xlerrValue;
        } else {
            s->n_strengths = n / 2U;
            for (size_t i = 0; i < s->n_strengths; i++) {
                s->strengths[i].re = flat[2U * i];
                s->strengths[i].im = flat[(2U * i) + 1U];
            }
        }
    }
    free(flat);
    if (code != 0) {
        samples_free(s);
    }
    return code;
}

/* Write n complex values (and the variances when given) as rows of the result. */
/* The variance has n_var rows; a shorter list repeats for each vector of a batch. */
static int put_rows(const rm_nufft_complex *values, const rm_nufft_complex_variance *variance, size_t n, size_t n_var)
{
    size_t columns = variance == NULL ? 2U : 5U;
    XLOPER12 *cells = result_begin(n, columns);
    if (cells == NULL) {
        return xlerrValue;
    }
    for (size_t i = 0; i < n; i++) {
        cells[(i * columns)].val.num = values[i].re;
        cells[(i * columns) + 1U].val.num = values[i].im;
        if (variance != NULL) {
            const rm_nufft_complex_variance *v = &variance[i % n_var];
            cells[(i * columns) + 2U].val.num = v->re;
            cells[(i * columns) + 3U].val.num = v->im;
            cells[(i * columns) + 4U].val.num = v->covariance;
        }
    }
    return 0;
}

/* ---- Shapes: one helper for each argument shape ---- */

typedef int32_t (*polar_fn)(rm_nufft_complex, rm_nufft_complex_variance, rm_nufft_polar_value *, rm_nufft_error *);

static XLOPER12 *xll_run_uncertainty(polar_fn fn, XLOPER12 *value, XLOPER12 *variance)
{
    double *v = NULL;
    double *var = NULL;
    size_t nv = 0;
    size_t nvar = 0;
    int code = read_numbers(value, &v, &nv);
    if (code == 0) {
        code = read_numbers(variance, &var, &nvar);
    }
    if (code == 0 && (nv != 2U || nvar != 3U)) {
        code = xlerrValue;
    }
    if (code == 0) {
        rm_nufft_complex c = {v[0], v[1]};
        rm_nufft_complex_variance cv = {var[0], var[1], var[2]};
        rm_nufft_polar_value out = {0.0, 0.0, 0.0, 0.0};
        code = status_code(fn(c, cv, &out, NULL));
        XLOPER12 *cells = code == 0 ? result_begin(1, 4) : NULL;
        if (code == 0 && cells == NULL) {
            code = xlerrValue;
        }
        if (code == 0) {
            cells[0].val.num = out.amplitude;
            cells[1].val.num = out.amplitude_std_dev;
            cells[2].val.num = out.phase;
            cells[3].val.num = out.phase_std_dev;
        }
    }
    free(v);
    free(var);
    return finish(code);
}

typedef int32_t (*nudft_fn)(const double *, size_t, const rm_nufft_complex *, size_t, int32_t, rm_nufft_complex *,
                            size_t, rm_nufft_error *);

static XLOPER12 *xll_run_nudft(nudft_fn fn, XLOPER12 *points, XLOPER12 *strengths, double sign, double out)
{
    samples s;
    int32_t flag = 0;
    size_t n_out = 0;
    rm_nufft_complex *result = NULL;
    int code = to_sign(sign, &flag);
    if (code == 0) {
        code = to_count(out, &n_out);
    }
    if (code == 0 && n_out == 0U) {
        code = xlerrNum;
    }
    if (code == 0) {
        code = samples_read(&s, points, strengths);
    }
    if (code == 0) {
        result = calloc(n_out, sizeof *result);
        code = result == NULL ? xlerrValue : status_code(fn(s.points, s.n_points, s.strengths, s.n_strengths, flag, result, n_out, NULL));
        if (code == 0) {
            code = put_rows(result, NULL, n_out, 1U);
        }
        samples_free(&s);
    }
    free(result);
    return finish(code);
}

typedef int32_t (*nudft_u_fn)(const double *, size_t, const rm_nufft_complex *, size_t, const rm_nufft_complex *,
                              size_t, const double *, size_t, int32_t, rm_nufft_complex *, size_t,
                              rm_nufft_complex_variance *, size_t, rm_nufft_error *);

static XLOPER12 *xll_run_nudft_u(nudft_u_fn fn, XLOPER12 *points, XLOPER12 *strengths, XLOPER12 *std_dev, double sign,
                                 double out)
{
    samples s;
    int32_t flag = 0;
    size_t n_out = 0;
    double *sd = NULL;
    size_t n_sd = 0;
    rm_nufft_complex *result = NULL;
    rm_nufft_complex_variance *variance = NULL;
    int code = to_sign(sign, &flag);
    if (code == 0) {
        code = to_count(out, &n_out);
    }
    if (code == 0 && n_out == 0U) {
        code = xlerrNum;
    }
    if (code == 0) {
        code = read_numbers(std_dev, &sd, &n_sd);
    }
    if (code == 0 && n_sd != 1U && n_sd != 2U) {
        code = xlerrValue;
    }
    if (code == 0) {
        code = samples_read(&s, points, strengths);
    }
    if (code == 0) {
        rm_nufft_complex std_strengths = {sd[0], sd[n_sd - 1U]};
        double std_points = 0.0;
        result = calloc(n_out, sizeof *result);
        variance = calloc(n_out, sizeof *variance);
        if (result == NULL || variance == NULL) {
            code = xlerrValue;
        } else {
            code = status_code(fn(s.points, s.n_points, s.strengths, s.n_strengths, &std_strengths, 1U, &std_points, 1U,
                                  flag, result, n_out, variance, n_out, NULL));
        }
        if (code == 0) {
            code = put_rows(result, variance, n_out, n_out);
        }
        samples_free(&s);
    }
    free(sd);
    free(result);
    free(variance);
    return finish(code);
}

typedef int32_t (*line_fn)(const double *, size_t, const rm_nufft_complex *, size_t, int32_t, double,
                           rm_nufft_complex *, size_t, rm_nufft_complex *, size_t, rm_nufft_error *);

static XLOPER12 *xll_run_line(line_fn fn, XLOPER12 *points, XLOPER12 *strengths, double sign, double eps, double out,
                              double scratch)
{
    samples s;
    int32_t flag = 0;
    size_t n_out = 0;
    size_t n_scratch = 0;
    rm_nufft_complex *result = NULL;
    rm_nufft_complex *work = NULL;
    int code = to_sign(sign, &flag);
    if (code == 0) {
        code = to_count(out, &n_out);
    }
    if (code == 0) {
        code = to_count(scratch, &n_scratch);
    }
    if (code == 0 && n_out == 0U) {
        code = xlerrNum;
    }
    if (code == 0) {
        code = samples_read(&s, points, strengths);
    }
    if (code == 0) {
        result = calloc(n_out, sizeof *result);
        work = calloc(n_scratch == 0U ? 1U : n_scratch, sizeof *work);
        if (result == NULL || work == NULL) {
            code = xlerrValue;
        } else {
            code = status_code(fn(s.points, s.n_points, s.strengths, s.n_strengths, flag, eps, result, n_out, work,
                                  n_scratch, NULL));
        }
        if (code == 0) {
            code = put_rows(result, NULL, n_out, 1U);
        }
        samples_free(&s);
    }
    free(result);
    free(work);
    return finish(code);
}

/* ---- Shapes of the later parts: line with variance, grid, plan ---- */

/* The state of one call: the inputs read from the cells and the buffers for the C call. */
typedef struct {
    samples s;
    int32_t flag;
    int32_t order;
    double eps;
    size_t n_out;
    size_t n_var;
    size_t n_scratch;
    size_t count;
    size_t shape[3];
    rm_nufft_complex std_strengths;
    double std_points[3];
    rm_nufft_complex *out;
    rm_nufft_complex_variance *variance;
    rm_nufft_complex *work;
    size_t *order_buf;
} call_state;

static void call_init(call_state *c)
{
    memset(c, 0, sizeof *c);
}

static void call_free(call_state *c)
{
    samples_free(&c->s);
    free(c->out);
    free(c->variance);
    free(c->work);
    free(c->order_buf);
    call_init(c);
}

/* The sign, the tolerance, the output length and the scratch length. */
static int call_args(call_state *c, double sign, double eps, double out, double scratch)
{
    int code = to_sign(sign, &c->flag);
    c->eps = eps;
    if (code == 0) {
        code = to_count(out, &c->n_out);
    }
    if (code == 0) {
        code = to_count(scratch, &c->n_scratch);
    }
    if (code == 0 && c->n_out == 0U) {
        code = xlerrNum;
    }
    c->n_var = c->n_out;
    return code;
}

/* The standard deviation of the strengths: one cell, or the real and the imaginary part. */
static int call_std(call_state *c, XLOPER12 *std_dev)
{
    double *sd = NULL;
    size_t n_sd = 0;
    int code = read_numbers(std_dev, &sd, &n_sd);
    if (code == 0 && n_sd != 1U && n_sd != 2U) {
        code = xlerrValue;
    }
    if (code == 0) {
        c->std_strengths.re = sd[0];
        c->std_strengths.im = sd[n_sd - 1U];
    }
    free(sd);
    return code;
}

/* The shape: exactly dims whole numbers above 0. */
static int call_shape(call_state *c, XLOPER12 *shape, size_t dims)
{
    double *v = NULL;
    size_t n = 0;
    int code = read_numbers(shape, &v, &n);
    if (code == 0 && n != dims) {
        code = xlerrValue;
    }
    for (size_t i = 0; i < dims && code == 0; i++) {
        code = to_count(v[i], &c->shape[i]);
        if (code == 0 && c->shape[i] == 0U) {
            code = xlerrNum;
        }
    }
    free(v);
    return code;
}

/* The setup of a plan: count, sign, tolerance, order of the modes (0 rising, 1 as the FFT). */
static int call_setup(call_state *c, XLOPER12 *setup)
{
    double *v = NULL;
    size_t n = 0;
    int code = read_numbers(setup, &v, &n);
    if (code == 0 && n != 4U) {
        code = xlerrValue;
    }
    if (code == 0) {
        code = to_count(v[0], &c->count);
    }
    if (code == 0) {
        code = to_sign(v[1], &c->flag);
        c->eps = v[2];
    }
    if (code == 0) {
        c->order = v[3] == 0.0 ? RM_NUFFT_ORDER_RISING : RM_NUFFT_ORDER_FFT;
        code = (v[3] == 0.0 || v[3] == 1.0) ? 0 : xlerrNum;
    }
    free(v);
    return code;
}

/* Memory for the result, the variance, the scratch and the order list. */
static int call_alloc(call_state *c, bool with_variance)
{
    size_t n_order = c->s.n_points == 0U ? 1U : c->s.n_points;
    c->out = calloc(c->n_out, sizeof *c->out);
    c->work = calloc(c->n_scratch == 0U ? 1U : c->n_scratch, sizeof *c->work);
    c->order_buf = calloc(n_order, sizeof *c->order_buf);
    if (with_variance) {
        c->variance = calloc(c->n_var == 0U ? 1U : c->n_var, sizeof *c->variance);
    }
    if (c->out == NULL || c->work == NULL || c->order_buf == NULL || (with_variance && c->variance == NULL)) {
        return xlerrValue;
    }
    return 0;
}

static XLOPER12 *call_finish(call_state *c, int code, bool with_variance)
{
    if (code == 0 && with_variance && c->n_var == 0U) {
        code = xlerrNum;
    }
    if (code == 0) {
        code = put_rows(c->out, with_variance ? c->variance : NULL, c->n_out, c->n_var);
    }
    call_free(c);
    return finish(code);
}

typedef int32_t (*line_u_fn)(const double *, size_t, const rm_nufft_complex *, size_t, const rm_nufft_complex *, size_t,
                             const double *, size_t, int32_t, double, rm_nufft_complex *, size_t,
                             rm_nufft_complex_variance *, size_t, rm_nufft_complex *, size_t, rm_nufft_error *);

static XLOPER12 *xll_run_line_u(line_u_fn fn, XLOPER12 *points, XLOPER12 *strengths, XLOPER12 *std_dev, double sign,
                                double eps, double out, double variance, double scratch)
{
    call_state c;
    int code;
    call_init(&c);
    code = call_args(&c, sign, eps, out, scratch);
    if (code == 0) {
        code = to_count(variance, &c.n_var);
    }
    if (code == 0) {
        code = call_std(&c, std_dev);
    }
    if (code == 0) {
        code = samples_read(&c.s, points, strengths);
    }
    if (code == 0) {
        code = call_alloc(&c, true);
    }
    if (code == 0) {
        code = status_code(fn(c.s.points, c.s.n_points, c.s.strengths, c.s.n_strengths, &c.std_strengths, 1U,
                              c.std_points, 1U, c.flag, c.eps, c.out, c.n_out, c.variance, c.n_var, c.work,
                              c.n_scratch, NULL));
    }
    return call_finish(&c, code, true);
}

/* A grid point has dims coordinates: the cells hold n_points * dims numbers. */
static int grid_points(call_state *c, size_t dims)
{
    if (c->s.n_points % dims != 0U) {
        return xlerrValue;
    }
    c->s.n_points /= dims;
    return 0;
}

typedef int32_t (*grid_fn)(const double *, size_t, const rm_nufft_complex *, size_t, const size_t *, int32_t, double,
                           rm_nufft_complex *, size_t, rm_nufft_complex *, size_t, rm_nufft_error *);

static XLOPER12 *xll_run_grid(grid_fn fn, size_t dims, XLOPER12 *points, XLOPER12 *strengths, XLOPER12 *shape,
                              double sign, double eps, double out, double scratch)
{
    call_state c;
    int code;
    call_init(&c);
    code = call_args(&c, sign, eps, out, scratch);
    if (code == 0) {
        code = call_shape(&c, shape, dims);
    }
    if (code == 0) {
        code = samples_read(&c.s, points, strengths);
    }
    if (code == 0) {
        code = grid_points(&c, dims);
    }
    if (code == 0) {
        code = call_alloc(&c, false);
    }
    if (code == 0) {
        code = status_code(fn(c.s.points, c.s.n_points, c.s.strengths, c.s.n_strengths, c.shape, c.flag, c.eps, c.out,
                              c.n_out, c.work, c.n_scratch, NULL));
    }
    return call_finish(&c, code, false);
}

typedef int32_t (*grid_u_fn)(const double *, size_t, const rm_nufft_complex *, size_t, const rm_nufft_complex *, size_t,
                             const double *, size_t, const size_t *, int32_t, double, rm_nufft_complex *, size_t,
                             rm_nufft_complex_variance *, size_t, rm_nufft_complex *, size_t, rm_nufft_error *);

static XLOPER12 *xll_run_grid_u(grid_u_fn fn, size_t dims, XLOPER12 *points, XLOPER12 *strengths, XLOPER12 *shape,
                                XLOPER12 *std_dev, double sign, double eps, double buffers, double scratch)
{
    call_state c;
    int code;
    call_init(&c);
    code = call_args(&c, sign, eps, buffers, scratch);
    if (code == 0) {
        code = call_shape(&c, shape, dims);
    }
    if (code == 0) {
        code = call_std(&c, std_dev);
    }
    if (code == 0) {
        code = samples_read(&c.s, points, strengths);
    }
    if (code == 0) {
        code = grid_points(&c, dims);
    }
    if (code == 0) {
        code = call_alloc(&c, true);
    }
    if (code == 0) {
        code = status_code(fn(c.s.points, c.s.n_points, c.s.strengths, c.s.n_strengths, &c.std_strengths, 1U,
                              c.std_points, 1U, c.shape, c.flag, c.eps, c.out, c.n_out, c.variance, c.n_var, c.work,
                              c.n_scratch, NULL));
    }
    return call_finish(&c, code, true);
}

typedef int32_t (*batch_fn)(const double *, size_t, const rm_nufft_complex *, size_t, size_t, int32_t, double, int32_t,
                            rm_nufft_complex *, size_t, size_t *, size_t, rm_nufft_complex *, size_t,
                            rm_nufft_error *);

static XLOPER12 *xll_run_batch(batch_fn fn, XLOPER12 *points, XLOPER12 *strengths, XLOPER12 *setup, double out,
                               double memory)
{
    call_state c;
    int code;
    call_init(&c);
    code = call_args(&c, 1.0, 0.0, out, memory);
    if (code == 0) {
        code = call_setup(&c, setup);
    }
    if (code == 0) {
        code = samples_read(&c.s, points, strengths);
    }
    if (code == 0) {
        code = call_alloc(&c, false);
    }
    if (code == 0) {
        code = status_code(fn(c.s.points, c.s.n_points, c.s.strengths, c.s.n_strengths, c.count, c.flag, c.eps,
                              c.order, c.out, c.n_out, c.order_buf, c.s.n_points, c.work, c.n_scratch, NULL));
    }
    return call_finish(&c, code, false);
}

typedef int32_t (*batch_u_fn)(const double *, size_t, const rm_nufft_complex *, size_t, const rm_nufft_complex *,
                              size_t, const double *, size_t, size_t, int32_t, double, int32_t, rm_nufft_complex *,
                              size_t, rm_nufft_complex_variance *, size_t, size_t *, size_t, rm_nufft_complex *, size_t,
                              rm_nufft_error *);

static XLOPER12 *xll_run_batch_u(batch_u_fn fn, XLOPER12 *points, XLOPER12 *strengths, XLOPER12 *std_dev,
                                 XLOPER12 *setup, double out, double variance, double memory)
{
    call_state c;
    int code;
    call_init(&c);
    code = call_args(&c, 1.0, 0.0, out, memory);
    if (code == 0) {
        code = to_count(variance, &c.n_var);
    }
    if (code == 0) {
        code = call_setup(&c, setup);
    }
    if (code == 0) {
        code = call_std(&c, std_dev);
    }
    if (code == 0) {
        code = samples_read(&c.s, points, strengths);
    }
    if (code == 0) {
        code = call_alloc(&c, true);
    }
    if (code == 0) {
        code = status_code(fn(c.s.points, c.s.n_points, c.s.strengths, c.s.n_strengths, &c.std_strengths, 1U,
                              c.std_points, 1U, c.count, c.flag, c.eps, c.order, c.out, c.n_out, c.variance, c.n_var,
                              c.order_buf, c.s.n_points, c.work, c.n_scratch, NULL));
    }
    return call_finish(&c, code, true);
}

/* ---- Working lengths and the type 3 transform ---- */

/* Put one whole number in a 1 x 1 result. */
static int put_length(size_t len)
{
    XLOPER12 *cells = result_begin(1U, 1U);
    if (cells == NULL) {
        return xlerrValue;
    }
    cells[0].val.num = (double)len;
    return 0;
}

typedef int32_t (*len_fn)(size_t, double, size_t *, rm_nufft_error *);

static XLOPER12 *xll_run_len(len_fn fn, double n, double eps)
{
    size_t count = 0;
    size_t len = 0;
    int code = to_count(n, &count);
    if (code == 0) {
        code = status_code(fn(count, eps, &len, NULL));
    }
    if (code == 0) {
        code = put_length(len);
    }
    return finish(code);
}

typedef int32_t (*grid_len_fn)(const size_t *, double, size_t *, rm_nufft_error *);

static XLOPER12 *xll_run_grid_len(grid_len_fn fn, size_t dims, XLOPER12 *shape, double eps)
{
    call_state c;
    size_t len = 0;
    int code;
    call_init(&c);
    code = call_shape(&c, shape, dims);
    if (code == 0) {
        code = status_code(fn(c.shape, eps, &len, NULL));
    }
    if (code == 0) {
        code = put_length(len);
    }
    call_free(&c);
    return finish(code);
}

/* The points and the targets of a type 3 call have dims coordinates each. */
static int split_coords(double **values, size_t *n, size_t dims)
{
    if (*n % dims != 0U || *n == 0U) {
        return xlerrValue;
    }
    (void)values;
    *n /= dims;
    return 0;
}

typedef int32_t (*len3_fn)(const double *, size_t, const double *, size_t, double, size_t *, rm_nufft_error *);

static XLOPER12 *xll_run_len3(len3_fn fn, size_t dims, XLOPER12 *points, XLOPER12 *targets, double eps)
{
    double *p = NULL;
    double *t = NULL;
    size_t n_p = 0;
    size_t n_t = 0;
    size_t len = 0;
    int code = read_numbers(points, &p, &n_p);
    if (code == 0) {
        code = read_numbers(targets, &t, &n_t);
    }
    if (code == 0) {
        code = split_coords(&p, &n_p, dims);
    }
    if (code == 0) {
        code = split_coords(&t, &n_t, dims);
    }
    if (code == 0) {
        code = status_code(fn(p, n_p, t, n_t, eps, &len, NULL));
    }
    if (code == 0) {
        code = put_length(len);
    }
    free(p);
    free(t);
    return finish(code);
}

typedef int32_t (*nufft3_fn)(const double *, size_t, const rm_nufft_complex *, size_t, const double *, size_t, int32_t,
                             double, rm_nufft_complex *, size_t, rm_nufft_complex *, size_t, rm_nufft_error *);

static XLOPER12 *xll_run_nufft3(nufft3_fn fn, size_t dims, XLOPER12 *points, XLOPER12 *strengths, XLOPER12 *targets,
                                double sign, double eps, double out, double scratch)
{
    call_state c;
    double *t = NULL;
    size_t n_t = 0;
    int code;
    call_init(&c);
    code = call_args(&c, sign, eps, out, scratch);
    if (code == 0) {
        code = read_numbers(targets, &t, &n_t);
    }
    if (code == 0) {
        code = split_coords(&t, &n_t, dims);
    }
    if (code == 0) {
        code = samples_read(&c.s, points, strengths);
    }
    if (code == 0) {
        code = grid_points(&c, dims);
    }
    if (code == 0) {
        code = call_alloc(&c, false);
    }
    if (code == 0) {
        code = status_code(fn(c.s.points, c.s.n_points, c.s.strengths, c.s.n_strengths, t, n_t, c.flag, c.eps, c.out,
                              c.n_out, c.work, c.n_scratch, NULL));
    }
    free(t);
    return call_finish(&c, code, false);
}

typedef int32_t (*nufft3_u_fn)(const double *, size_t, const rm_nufft_complex *, size_t, const rm_nufft_complex *,
                               size_t, const double *, size_t, const double *, size_t, int32_t, double,
                               rm_nufft_complex *, size_t, rm_nufft_complex_variance *, size_t, rm_nufft_complex *,
                               size_t, rm_nufft_error *);

static XLOPER12 *xll_run_nufft3_u(nufft3_u_fn fn, size_t dims, XLOPER12 *points, XLOPER12 *strengths,
                                  XLOPER12 *targets, XLOPER12 *std_dev, double sign, double eps, double buffers,
                                  double scratch)
{
    call_state c;
    double *t = NULL;
    size_t n_t = 0;
    int code;
    call_init(&c);
    code = call_args(&c, sign, eps, buffers, scratch);
    if (code == 0) {
        code = read_numbers(targets, &t, &n_t);
    }
    if (code == 0) {
        code = split_coords(&t, &n_t, dims);
    }
    if (code == 0) {
        code = call_std(&c, std_dev);
    }
    if (code == 0) {
        code = samples_read(&c.s, points, strengths);
    }
    if (code == 0) {
        code = grid_points(&c, dims);
    }
    if (code == 0) {
        code = call_alloc(&c, true);
    }
    if (code == 0) {
        code = status_code(fn(c.s.points, c.s.n_points, c.s.strengths, c.s.n_strengths, &c.std_strengths, 1U,
                              c.std_points, 1U, t, n_t, c.flag, c.eps, c.out, c.n_out, c.variance, c.n_var, c.work,
                              c.n_scratch, NULL));
    }
    free(t);
    return call_finish(&c, code, true);
}

/* ---- The functions: each row of udf_list.h gives xll_<name> ---- */

#define XLL_DEFINE_line_u(fn)                                                                       \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, double d, double e, double f, double g, \
                                  double h);                                                    \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, double d, double e, double f, double g, \
                                  double h)                                                     \
    {                                                                                           \
        return xll_run_line_u(rm_nufft_##fn, a, b, c, d, e, f, g, h);                           \
    }
#define XLL_DEFINE_GRID(fn, dims)                                                                   \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, double d, double e, double f, double g); \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, double d, double e, double f, double g)  \
    {                                                                                           \
        return xll_run_grid(rm_nufft_##fn, dims, a, b, c, d, e, f, g);                          \
    }
#define XLL_DEFINE_grid2(fn) XLL_DEFINE_GRID(fn, 2U)
#define XLL_DEFINE_grid3(fn) XLL_DEFINE_GRID(fn, 3U)
#define XLL_DEFINE_GRID_U(fn, dims)                                                                 \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, double e, double f, double g, \
                                  double h);                                                    \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, double e, double f, double g, \
                                  double h)                                                     \
    {                                                                                           \
        return xll_run_grid_u(rm_nufft_##fn, dims, a, b, c, d, e, f, g, h);                     \
    }
#define XLL_DEFINE_grid2_u(fn) XLL_DEFINE_GRID_U(fn, 2U)
#define XLL_DEFINE_grid3_u(fn) XLL_DEFINE_GRID_U(fn, 3U)
#define XLL_DEFINE_batch(fn)                                                                        \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, double d, double e);       \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, double d, double e)        \
    {                                                                                           \
        return xll_run_batch(rm_nufft_##fn, a, b, c, d, e);                                     \
    }
#define XLL_DEFINE_batch_u(fn)                                                                      \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, double e, double f, double g); \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, double e, double f, double g)  \
    {                                                                                           \
        return xll_run_batch_u(rm_nufft_##fn, a, b, c, d, e, f, g);                             \
    }

#define XLL_DEFINE_len(fn)                                                                          \
    XLL_EXPORT XLOPER12 *xll_##fn(double a, double b);                                              \
    XLL_EXPORT XLOPER12 *xll_##fn(double a, double b)                                               \
    {                                                                                               \
        return xll_run_len(rm_nufft_##fn, a, b);                                                    \
    }
#define XLL_DEFINE_GRID_LEN(fn, dims)                                                               \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, double b);                                           \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, double b)                                            \
    {                                                                                               \
        return xll_run_grid_len(rm_nufft_##fn, dims, a, b);                                         \
    }
#define XLL_DEFINE_grid_len2(fn) XLL_DEFINE_GRID_LEN(fn, 2U)
#define XLL_DEFINE_grid_len3(fn) XLL_DEFINE_GRID_LEN(fn, 3U)
#define XLL_DEFINE_LEN3(fn, dims)                                                                   \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, double c);                              \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, double c)                               \
    {                                                                                               \
        return xll_run_len3(rm_nufft_##fn, dims, a, b, c);                                          \
    }
#define XLL_DEFINE_len3_1(fn) XLL_DEFINE_LEN3(fn, 1U)
#define XLL_DEFINE_len3_2(fn) XLL_DEFINE_LEN3(fn, 2U)
#define XLL_DEFINE_len3_3(fn) XLL_DEFINE_LEN3(fn, 3U)
#define XLL_DEFINE_T3(fn, dims)                                                                     \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, double d, double e, double f, double g); \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, double d, double e, double f, double g)  \
    {                                                                                               \
        return xll_run_nufft3(rm_nufft_##fn, dims, a, b, c, d, e, f, g);                            \
    }
#define XLL_DEFINE_t3_1(fn) XLL_DEFINE_T3(fn, 1U)
#define XLL_DEFINE_t3_2(fn) XLL_DEFINE_T3(fn, 2U)
#define XLL_DEFINE_t3_3(fn) XLL_DEFINE_T3(fn, 3U)
#define XLL_DEFINE_T3_U(fn, dims)                                                                   \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, double e, double f, double g, \
                                  double h);                                                    \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, double e, double f, double g, \
                                  double h)                                                     \
    {                                                                                           \
        return xll_run_nufft3_u(rm_nufft_##fn, dims, a, b, c, d, e, f, g, h);                   \
    }
#define XLL_DEFINE_t3_1_u(fn) XLL_DEFINE_T3_U(fn, 1U)
#define XLL_DEFINE_t3_2_u(fn) XLL_DEFINE_T3_U(fn, 2U)
#define XLL_DEFINE_t3_3_u(fn) XLL_DEFINE_T3_U(fn, 3U)

#define XLL_DEFINE_uncertainty(fn)                                                                  \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b);                                        \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b)                                         \
    {                                                                                               \
        return xll_run_uncertainty(rm_nufft_##fn, a, b);                                            \
    }
#define XLL_DEFINE_nudft(fn)                                                                        \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, double c, double d);                    \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, double c, double d)                     \
    {                                                                                               \
        return xll_run_nudft(rm_nufft_##fn, a, b, c, d);                                            \
    }
#define XLL_DEFINE_nudft_u(fn)                                                                      \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, double d, double e);       \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, double d, double e)        \
    {                                                                                               \
        return xll_run_nudft_u(rm_nufft_##fn, a, b, c, d, e);                                       \
    }
#define XLL_DEFINE_line(fn)                                                                         \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, double c, double d, double e, double f); \
    XLL_EXPORT XLOPER12 *xll_##fn(XLOPER12 *a, XLOPER12 *b, double c, double d, double e, double f)  \
    {                                                                                               \
        return xll_run_line(rm_nufft_##fn, a, b, c, d, e, f);                                       \
    }

#define XLL_UDF(fn, id, shape, types, args, help) XLL_DEFINE_##shape(fn)
#include "udf_list.h"
#undef XLL_UDF

/* ---- Registration ---- */

typedef struct {
    const char *procedure;
    const char *types;
    const char *name;
    const char *args;
    const char *help;
} udf_row;

static const udf_row udf_rows[] = {
#define XLL_UDF(fn, id, shape, types, args, help) {"xll_" #fn, types, "NUFFT." id, args, help},
#include "udf_list.h"
#undef XLL_UDF
};

/* Write a counted string. A string of more than 255 characters is refused. */
static bool put_counted(XCHAR *dst, size_t capacity, const char *text)
{
    size_t len = strlen(text);
    if (len > XLL_STR_MAX) {
        return false;
    }
    if (len + 1U > capacity) {
        return false;
    }
    dst[0] = (XCHAR)len;
    for (size_t i = 0; i < len && i + 1U < capacity; i++) {
        dst[i + 1U] = (XCHAR)(unsigned char)text[i];
    }
    return true;
}

static void set_text(XLOPER12 *op, XCHAR *buffer)
{
    memset(op, 0, sizeof *op);
    op->xltype = xltypeStr;
    op->val.str = buffer;
}

static bool register_row(const udf_row *row, const XLOPER12 *module)
{
    XCHAR text[5][XLL_STR_MAX + 1U];
    XLOPER12 ops[XLL_REGISTER_ARGS];
    XLOPER12 res;
    const char *fields[5];
    int rc;
    fields[0] = row->procedure;
    fields[1] = row->types;
    fields[2] = row->name;
    fields[3] = row->args;
    fields[4] = row->help;
    memset(ops, 0, sizeof ops);
    memset(&res, 0, sizeof res);
    ops[0] = *module;
    for (size_t i = 0; i < 3U; i++) {
        if (!put_counted(text[i], XLL_STR_MAX + 1U, fields[i])) {
            return false;
        }
        set_text(&ops[i + 1U], text[i]);
    }
    if (!put_counted(text[3], XLL_STR_MAX + 1U, row->args)) {
        return false;
    }
    set_text(&ops[4], text[3]);
    ops[5].xltype = xltypeNum;
    ops[5].val.num = 1.0;
    if (!put_counted(text[4], XLL_STR_MAX + 1U, "ricemath nufft")) {
        return false;
    }
    set_text(&ops[6], text[4]);
    ops[7].xltype = xltypeMissing;
    ops[8].xltype = xltypeMissing;
    {
        XCHAR help[XLL_STR_MAX + 1U];
        XLOPER12 *args[XLL_REGISTER_ARGS];
        if (!put_counted(help, XLL_STR_MAX + 1U, row->help)) {
            return false;
        }
        set_text(&ops[9], help);
        for (size_t i = 0; i < (size_t)XLL_REGISTER_ARGS; i++) {
            args[i] = &ops[i];
        }
        rc = excel12v(xlfRegister, &res, XLL_REGISTER_ARGS, args);
    }
    release(&res);
    return rc == xlretSuccess;
}

int xlAutoOpen(void)
{
    XLOPER12 module;
    XLOPER12 *no_args[1] = {NULL};
    bool ok = true;
    memset(&module, 0, sizeof module);
    if (excel12v(xlGetName, &module, 0, no_args) != xlretSuccess) {
        return 0;
    }
    for (size_t i = 0; i < sizeof udf_rows / sizeof udf_rows[0]; i++) {
        ok = register_row(&udf_rows[i], &module) && ok;
    }
    release(&module);
    return ok ? 1 : 0;
}

int xlAutoClose(void)
{
    return 1;
}

/* The add-in manager asks for the name with the number 1. */
XLOPER12 *xlAddInManagerInfo12(XLOPER12 *action)
{
    static _Thread_local XCHAR title[32];
    uint32_t type = action->xltype & xltypeMask;
    bool asks_name = (type == xltypeNum && action->val.num == 1.0) || (type == xltypeInt && action->val.w == 1);
    if (!asks_name || !put_counted(title, sizeof title / sizeof title[0], "ricemath nufft")) {
        return result_error(xlerrValue);
    }
    memset(&tl_result, 0, sizeof tl_result);
    set_text(&tl_result, title);
    return &tl_result;
}
