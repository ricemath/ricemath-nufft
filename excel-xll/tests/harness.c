/* Test harness for the XLL: a console program that plays the host.
 * It exports MdCallBack12, loads the XLL, calls xlAutoOpen, checks the registrations, and calls
 * each function through GetProcAddress. Usage: harness <xll> <results.tsv> <fixtures dir>
 * (the last two are for the replay of later parts). Exit code 0 means every check passed. */
#include <math.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

#include "ricemath_nufft.h"
#include "xll_abi.h"

#define MAX_REGISTERED 64
#define TEXT_MAX 512

typedef struct {
    char procedure[TEXT_MAX];
    char types[TEXT_MAX];
    char name[TEXT_MAX];
    char category[TEXT_MAX];
} registration;

static registration g_registered[MAX_REGISTERED];
static size_t g_registered_count = 0;
static int g_free_calls = 0;
static int g_failures = 0;
static int g_checks = 0;

static const double g_coerced[2] = {3.0, 4.0};

static void check(bool ok, const char *what)
{
    g_checks++;
    if (!ok) {
        g_failures++;
        (void)printf("FAIL: %s\n", what);
    }
}

/* Counted wide string to plain text. */
static void to_text(const XLOPER12 *op, char *out, size_t capacity)
{
    out[0] = '\0';
    if ((op->xltype & xltypeMask) == xltypeStr && op->val.str != NULL && capacity > 0U) {
        size_t len = op->val.str[0];
        size_t i = 0;
        for (; i < len && i + 1U < capacity; i++) {
            out[i] = (char)op->val.str[i + 1U];
        }
        out[i] = '\0';
    }
}

/* ---- The host call back ---- */

__declspec(dllexport) int MdCallBack12(int xlfn, int count, XLOPER12 **opers, XLOPER12 *res);

static XCHAR g_module_name[16] = {10, 'h', 'a', 'r', 'n', 'e', 's', 's', '.', 'x', 'l'};

int MdCallBack12(int xlfn, int count, XLOPER12 **opers, XLOPER12 *res)
{
    if (xlfn == xlfRegister && count >= 7 && g_registered_count < MAX_REGISTERED) {
        registration *r = &g_registered[g_registered_count++];
        to_text(opers[1], r->procedure, sizeof r->procedure);
        to_text(opers[2], r->types, sizeof r->types);
        to_text(opers[3], r->name, sizeof r->name);
        to_text(opers[6], r->category, sizeof r->category);
        memset(res, 0, sizeof *res);
        res->xltype = xltypeNum;
        res->val.num = (double)g_registered_count;
        return xlretSuccess;
    }
    if (xlfn == xlGetName) {
        memset(res, 0, sizeof *res);
        res->xltype = xltypeStr | xlbitXLFree;
        res->val.str = g_module_name;
        return xlretSuccess;
    }
    if (xlfn == xlFree) {
        g_free_calls++;
        return xlretSuccess;
    }
    if (xlfn == xlCoerce && count == 2) {
        /* Any reference becomes a one-row block of two numbers: 3 and 4. */
        static XLOPER12 cells[2];
        for (size_t i = 0; i < 2U; i++) {
            cells[i].xltype = xltypeNum;
            cells[i].val.num = g_coerced[i];
        }
        memset(res, 0, sizeof *res);
        res->xltype = xltypeMulti | xlbitXLFree;
        res->val.array.lparray = cells;
        res->val.array.rows = 1;
        res->val.array.columns = 2;
        return xlretSuccess;
    }
    return xlretInvXlfn;
}

/* ---- The table of the functions: the same list as the XLL ---- */

typedef struct {
    const char *procedure;
    const char *types;
    const char *name;
} expected_row;

static const expected_row g_expected[] = {
#define XLL_UDF(fn, id, shape, types, args, help) {"xll_" #fn, types, "NUFFT." id},
#include "udf_list.h"
#undef XLL_UDF
};

/* ---- Operands ---- */

static void make_block(XLOPER12 *op, XLOPER12 *cells, const double *values, int rows, int columns)
{
    for (int i = 0; i < rows * columns; i++) {
        memset(&cells[i], 0, sizeof cells[i]);
        cells[i].xltype = xltypeNum;
        cells[i].val.num = values[i];
    }
    memset(op, 0, sizeof *op);
    op->xltype = xltypeMulti;
    op->val.array.lparray = cells;
    op->val.array.rows = rows;
    op->val.array.columns = columns;
}

static bool same_bits(double a, double b)
{
    uint64_t ua = 0;
    uint64_t ub = 0;
    memcpy(&ua, &a, sizeof ua);
    memcpy(&ub, &b, sizeof ub);
    return ua == ub;
}

static bool is_error(const XLOPER12 *r, int code)
{
    return r != NULL && (r->xltype & xltypeMask) == xltypeErr && r->val.err == code;
}

/* The block r has rows x columns numbers equal to expected, bit for bit. */
static bool block_equals(const XLOPER12 *r, int rows, int columns, const double *expected)
{
    if (r == NULL || (r->xltype & xltypeMask) != xltypeMulti || (r->xltype & xlbitDLLFree) != 0U ||
        r->val.array.rows != rows || r->val.array.columns != columns) {
        return false;
    }
    for (int i = 0; i < rows * columns; i++) {
        if (!same_bits(r->val.array.lparray[i].val.num, expected[i])) {
            return false;
        }
    }
    return true;
}

typedef XLOPER12 *(*fn_uncertainty)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(*fn_nudft)(XLOPER12 *, XLOPER12 *, double, double);
typedef XLOPER12 *(*fn_nudft_u)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double);
typedef XLOPER12 *(*fn_line)(XLOPER12 *, XLOPER12 *, double, double, double, double);

static void (*load_proc(HMODULE xll, const char *name))(void)
{
    void (*proc)(void) = (void (*)(void))GetProcAddress(xll, name);
    check(proc != NULL, name);
    return proc;
}

/* ---- Checks ---- */

static void check_registration(void)
{
    size_t rows = sizeof g_expected / sizeof g_expected[0];
    check(g_registered_count == rows, "every row of udf_list.h is registered once (count)");
    for (size_t i = 0; i < rows; i++) {
        size_t seen = 0;
        for (size_t j = 0; j < g_registered_count; j++) {
            if (strcmp(g_registered[j].name, g_expected[i].name) == 0) {
                seen++;
                check(strcmp(g_registered[j].types, g_expected[i].types) == 0, "type text");
                check(strcmp(g_registered[j].procedure, g_expected[i].procedure) == 0, "procedure name");
                check(strcmp(g_registered[j].category, "ricemath nufft") == 0, "category");
            }
        }
        check(seen == 1U, g_expected[i].name);
    }
}

static void check_polar(HMODULE xll)
{
    fn_uncertainty fn = (fn_uncertainty)load_proc(xll, "xll_polar");
    XLOPER12 cv[2];
    XLOPER12 cvar[3];
    XLOPER12 value;
    XLOPER12 variance;
    const XLOPER12 *r;
    const double v[2] = {3.0, 4.0};
    const double var[3] = {0.01, 0.02, 0.003};
    const double bad[3] = {-1.0, 0.02, 0.003};
    rm_nufft_polar_value out = {0.0, 0.0, 0.0, 0.0};
    double expected[4];
    int32_t status;
    if (fn == NULL) {
        return;
    }
    make_block(&value, cv, v, 1, 2);
    make_block(&variance, cvar, var, 1, 3);
    status = rm_nufft_polar((rm_nufft_complex){3.0, 4.0}, (rm_nufft_complex_variance){0.01, 0.02, 0.003}, &out, NULL);
    check(status == RM_NUFFT_OK, "polar: C call");
    expected[0] = out.amplitude;
    expected[1] = out.amplitude_std_dev;
    expected[2] = out.phase;
    expected[3] = out.phase_std_dev;
    r = fn(&value, &variance);
    check(block_equals(r, 1, 4, expected), "polar: bits equal the C function");
    /* The same value as a reference: the host coerces it. */
    {
        XLOPER12 ref;
        int before = g_free_calls;
        memset(&ref, 0, sizeof ref);
        ref.xltype = xltypeSRef;
        r = fn(&ref, &variance);
        check(block_equals(r, 1, 4, expected), "polar: coerced reference gives the same bits");
        check(g_free_calls == before + 1, "polar: the coerced result is freed once");
    }
    make_block(&variance, cvar, bad, 1, 3);
    r = fn(&value, &variance);
    check(is_error(r, xlerrNum), "polar: negative variance gives #NUM!");
    {
        XLOPER12 text;
        memset(&text, 0, sizeof text);
        text.xltype = xltypeStr;
        r = fn(&text, &variance);
        check(is_error(r, xlerrValue), "polar: text gives #VALUE!");
    }
}

static void check_nudft(HMODULE xll)
{
    fn_nudft fn = (fn_nudft)load_proc(xll, "xll_nudft1_direct");
    fn_nudft_u fn_u = (fn_nudft_u)load_proc(xll, "xll_nudft1_direct_u");
    const double points[3] = {0.1, 0.5, -0.9};
    const double strengths[6] = {1.0, 0.5, -0.25, 2.0, 0.75, -1.5};
    const double sd[2] = {0.1, 0.2};
    XLOPER12 cp[3];
    XLOPER12 cs[6];
    XLOPER12 csd[2];
    XLOPER12 p;
    XLOPER12 s;
    XLOPER12 d;
    const XLOPER12 *r;
    rm_nufft_complex in[3];
    rm_nufft_complex out[4];
    rm_nufft_complex_variance var[4];
    rm_nufft_complex std_s = {0.1, 0.2};
    double std_p = 0.0;
    double expected[20];
    if (fn == NULL || fn_u == NULL) {
        return;
    }
    for (size_t i = 0; i < 3U; i++) {
        in[i].re = strengths[2U * i];
        in[i].im = strengths[(2U * i) + 1U];
    }
    make_block(&p, cp, points, 3, 1);
    make_block(&s, cs, strengths, 3, 2);
    make_block(&d, csd, sd, 1, 2);
    check(rm_nufft_nudft1_direct(points, 3, in, 3, RM_NUFFT_SIGN_MINUS, out, 4, NULL) == RM_NUFFT_OK, "nudft: C call");
    for (size_t i = 0; i < 4U; i++) {
        expected[2U * i] = out[i].re;
        expected[(2U * i) + 1U] = out[i].im;
    }
    r = fn(&p, &s, -1.0, 4.0);
    check(block_equals(r, 4, 2, expected), "nudft1_direct: bits equal the C function");
    check(is_error(fn(&p, &s, 2.0, 4.0), xlerrNum), "nudft1_direct: sign 2 gives #NUM!");
    check(is_error(fn(&p, &s, 1.0, 0.0), xlerrNum), "nudft1_direct: zero modes give #NUM!");
    check(is_error(fn(&p, &s, 1.0, 2.5), xlerrNum), "nudft1_direct: 2.5 modes give #NUM!");

    check(rm_nufft_nudft1_direct_u(points, 3, in, 3, &std_s, 1, &std_p, 1, RM_NUFFT_SIGN_PLUS, out, 4, var, 4, NULL) ==
              RM_NUFFT_OK,
          "nudft_u: C call");
    for (size_t i = 0; i < 4U; i++) {
        expected[5U * i] = out[i].re;
        expected[(5U * i) + 1U] = out[i].im;
        expected[(5U * i) + 2U] = var[i].re;
        expected[(5U * i) + 3U] = var[i].im;
        expected[(5U * i) + 4U] = var[i].covariance;
    }
    r = fn_u(&p, &s, &d, 1.0, 4.0);
    check(block_equals(r, 4, 5, expected), "nudft1_direct_u: bits equal the C function");
    check(is_error(fn_u(&p, &s, &d, 0.0, 4.0), xlerrNum), "nudft1_direct_u: sign 0 gives #NUM!");
}

static void check_line(HMODULE xll)
{
    fn_line fn = (fn_line)load_proc(xll, "xll_nufft1");
    const double points[3] = {0.1, 0.5, -0.9};
    const double strengths[6] = {1.0, 0.5, -0.25, 2.0, 0.75, -1.5};
    XLOPER12 cp[3];
    XLOPER12 cs[6];
    XLOPER12 p;
    XLOPER12 s;
    const XLOPER12 *r;
    rm_nufft_complex in[3];
    rm_nufft_complex out[8];
    rm_nufft_complex *scratch;
    size_t scratch_len = 0;
    double expected[16];
    const double eps = 1e-9;
    if (fn == NULL) {
        return;
    }
    for (size_t i = 0; i < 3U; i++) {
        in[i].re = strengths[2U * i];
        in[i].im = strengths[(2U * i) + 1U];
    }
    make_block(&p, cp, points, 3, 1);
    make_block(&s, cs, strengths, 3, 2);
    check(rm_nufft_scratch_len(8, eps, &scratch_len, NULL) == RM_NUFFT_OK, "nufft1: scratch length");
    scratch = calloc(scratch_len + 1U, sizeof *scratch);
    check(scratch != NULL, "nufft1: scratch memory");
    if (scratch == NULL) {
        return;
    }
    check(rm_nufft_nufft1(points, 3, in, 3, RM_NUFFT_SIGN_PLUS, eps, out, 8, scratch, scratch_len, NULL) == RM_NUFFT_OK,
          "nufft1: C call");
    for (size_t i = 0; i < 8U; i++) {
        expected[2U * i] = out[i].re;
        expected[(2U * i) + 1U] = out[i].im;
    }
    r = fn(&p, &s, 1.0, eps, 8.0, (double)scratch_len);
    check(block_equals(r, 8, 2, expected), "nufft1: bits equal the C function");
    check(is_error(fn(&p, &s, 3.0, eps, 8.0, (double)scratch_len), xlerrNum), "nufft1: sign 3 gives #NUM!");
    check(is_error(fn(&p, &s, 1.0, -1.0, 8.0, (double)scratch_len), xlerrNum), "nufft1: negative eps gives #NUM!");
    check(is_error(fn(&p, &s, 1.0, eps, 8.0, 1e300), xlerrNum), "nufft1: huge scratch gives #NUM!");
    free(scratch);
}

/* ---- Checks of the UDFs of part 2 ---- */

/* The C exports of the library that have a UDF row in part 1 and part 2. */
static const char *const g_in_scope[] = {
    "polar",          "nudft1_direct", "nudft1_direct_u", "nufft1",       "nufft2",       "nudft2_direct",
    "nufft1_u",       "nufft2_u",      "nufft1_2d",       "nufft1_2d_u",  "nufft2_2d",    "nufft2_2d_u",
    "nufft1_3d",      "nufft1_3d_u",   "nufft2_3d",       "nufft2_3d_u",  "nufft1_batch", "nufft2_batch",
    "nufft1_batch_u", "nufft2_batch_u",
};

static void check_scope(void)
{
    for (size_t i = 0; i < sizeof g_in_scope / sizeof g_in_scope[0]; i++) {
        char procedure[TEXT_MAX];
        bool found = false;
        (void)snprintf(procedure, sizeof procedure, "xll_%s", g_in_scope[i]);
        for (size_t j = 0; j < sizeof g_expected / sizeof g_expected[0]; j++) {
            found = found || strcmp(g_expected[j].procedure, procedure) == 0;
        }
        if (!found) {
            (void)printf("missing UDF row for the C export rm_nufft_%s\n", g_in_scope[i]);
        }
        check(found, g_in_scope[i]);
    }
}

typedef XLOPER12 *(*fn_grid_plain)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double, double);
typedef XLOPER12 *(*fn_line_u)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double, double, double);
typedef XLOPER12 *(*fn_grid_u)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double, double);
typedef XLOPER12 *(*fn_batch)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double);
typedef XLOPER12 *(*fn_batch_u)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double);

typedef struct {
    size_t n_points;
    size_t n_vals;
    size_t n_out;
    size_t n_modes;
    size_t scratch;
    size_t shape[3];
    double shape_d[3];
    double points[9];
    double vals[128];
    double sd[2];
    double setup[4];
    rm_nufft_complex in[64];
    rm_nufft_complex_variance var_buf[64];
    rm_nufft_complex out_buf[64];
    rm_nufft_complex std_s;
    double std_p[3];
    XLOPER12 cp[9];
    XLOPER12 cv[128];
    XLOPER12 csh[3];
    XLOPER12 csd[2];
    XLOPER12 cset[4];
    XLOPER12 p;
    XLOPER12 v;
    XLOPER12 sh;
    XLOPER12 d;
    XLOPER12 set;
} udf_case;

static udf_case g_case;
static const double g_case_eps = 1e-9;

/* Inputs for dims 1, 2 or 3: three points; type 1 has 3 strengths, type 2 has the modes. */
static void case_fill(udf_case *c, size_t dims, bool type2, size_t count)
{
    size_t modes = 1;
    memset(c, 0, sizeof *c);
    for (size_t i = 0; i < dims; i++) {
        c->shape[i] = dims == 1U ? 8U : 2U + i;
        c->shape_d[i] = (double)c->shape[i];
        modes *= c->shape[i];
    }
    c->n_points = 3;
    c->n_modes = modes;
    c->n_vals = (type2 ? modes : c->n_points) * count;
    c->n_out = (type2 ? c->n_points : modes) * count;
    for (size_t i = 0; i < c->n_points * dims; i++) {
        c->points[i] = (0.35 * (double)(i + 1U)) - 1.1;
    }
    for (size_t i = 0; i < 2U * c->n_vals; i++) {
        c->vals[i] = ((double)(i % 7U) * 0.25) - 0.5;
    }
    for (size_t i = 0; i < c->n_vals; i++) {
        c->in[i].re = c->vals[2U * i];
        c->in[i].im = c->vals[(2U * i) + 1U];
    }
    c->sd[0] = 0.1;
    c->sd[1] = 0.2;
    c->std_s.re = 0.1;
    c->std_s.im = 0.2;
    c->setup[0] = (double)count;
    c->setup[1] = 1.0;
    c->setup[2] = g_case_eps;
    c->setup[3] = 1.0;
    make_block(&c->p, c->cp, c->points, (int)(c->n_points * dims), 1);
    make_block(&c->v, c->cv, c->vals, (int)c->n_vals, 2);
    make_block(&c->sh, c->csh, c->shape_d, 1, (int)dims);
    make_block(&c->d, c->csd, c->sd, 1, 2);
    make_block(&c->set, c->cset, c->setup, 1, 4);
    (void)rm_nufft_scratch_len(modes, g_case_eps, &c->scratch, NULL);
    if (dims == 2U) {
        (void)rm_nufft_grid_scratch_len_2d(c->shape, g_case_eps, &c->scratch, NULL);
    } else if (dims == 3U) {
        (void)rm_nufft_grid_scratch_len_3d(c->shape, g_case_eps, &c->scratch, NULL);
    }
}

static void case_expect(const udf_case *c, bool with_var, double *expected)
{
    size_t cols = with_var ? 5U : 2U;
    for (size_t i = 0; i < c->n_out; i++) {
        expected[cols * i] = c->out_buf[i].re;
        expected[(cols * i) + 1U] = c->out_buf[i].im;
        if (with_var) {
            expected[(cols * i) + 2U] = c->var_buf[i].re;
            expected[(cols * i) + 3U] = c->var_buf[i].im;
            expected[(cols * i) + 4U] = c->var_buf[i].covariance;
        }
    }
}

/* The variance functions sum over doubled frequencies: scratch for 2 * modes + 1. */
static void case_double_scratch(udf_case *c)
{
    (void)rm_nufft_scratch_len((2U * c->n_modes) + 1U, g_case_eps, &c->scratch, NULL);
}

static rm_nufft_complex *case_scratch(const udf_case *c)
{
    return calloc(c->scratch + 1U, sizeof(rm_nufft_complex));
}

typedef int32_t (*c_line_u_fn)(const double *, size_t, const rm_nufft_complex *, size_t, const rm_nufft_complex *,
                               size_t, const double *, size_t, int32_t, double, rm_nufft_complex *, size_t,
                               rm_nufft_complex_variance *, size_t, rm_nufft_complex *, size_t, rm_nufft_error *);
typedef int32_t (*c_grid_fn)(const double *, size_t, const rm_nufft_complex *, size_t, const size_t *, int32_t, double,
                             rm_nufft_complex *, size_t, rm_nufft_complex *, size_t, rm_nufft_error *);
typedef int32_t (*c_grid_u_fn)(const double *, size_t, const rm_nufft_complex *, size_t, const rm_nufft_complex *,
                               size_t, const double *, size_t, const size_t *, int32_t, double, rm_nufft_complex *,
                               size_t, rm_nufft_complex_variance *, size_t, rm_nufft_complex *, size_t,
                               rm_nufft_error *);
typedef int32_t (*c_batch_fn)(const double *, size_t, const rm_nufft_complex *, size_t, size_t, int32_t, double,
                              int32_t, rm_nufft_complex *, size_t, size_t *, size_t, rm_nufft_complex *, size_t,
                              rm_nufft_error *);
typedef int32_t (*c_batch_u_fn)(const double *, size_t, const rm_nufft_complex *, size_t, const rm_nufft_complex *,
                                size_t, const double *, size_t, size_t, int32_t, double, int32_t, rm_nufft_complex *,
                                size_t, rm_nufft_complex_variance *, size_t, size_t *, size_t, rm_nufft_complex *,
                                size_t, rm_nufft_error *);

/* nufft2 and nudft2_direct: the same shapes as the part 1 functions. */
static void check_type2_plain(HMODULE xll)
{
    udf_case *c = &g_case;
    double expected[128];
    rm_nufft_complex *work;
    fn_line fn = (fn_line)load_proc(xll, "xll_nufft2");
    fn_nudft fn_d = (fn_nudft)load_proc(xll, "xll_nudft2_direct");
    case_fill(c, 1, true, 1);
    work = case_scratch(c);
    if (fn == NULL || fn_d == NULL || work == NULL) {
        free(work);
        return;
    }
    check(rm_nufft_nufft2(c->points, c->n_points, c->in, c->n_vals, RM_NUFFT_SIGN_PLUS, g_case_eps, c->out_buf,
                          c->n_out, work, c->scratch, NULL) == RM_NUFFT_OK,
          "nufft2: C call");
    case_expect(c, false, expected);
    check(block_equals(fn(&c->p, &c->v, 1.0, g_case_eps, (double)c->n_out, (double)c->scratch), (int)c->n_out, 2,
                       expected),
          "nufft2: bits equal the C function");
    check(is_error(fn(&c->p, &c->v, 0.0, g_case_eps, (double)c->n_out, (double)c->scratch), xlerrNum),
          "nufft2: sign 0 gives #NUM!");
    check(rm_nufft_nudft2_direct(c->points, c->n_points, c->in, c->n_vals, RM_NUFFT_SIGN_MINUS, c->out_buf, c->n_out,
                                 NULL) == RM_NUFFT_OK,
          "nudft2_direct: C call");
    case_expect(c, false, expected);
    check(block_equals(fn_d(&c->p, &c->v, -1.0, (double)c->n_out), (int)c->n_out, 2, expected),
          "nudft2_direct: bits equal the C function");
    check(is_error(fn_d(&c->p, &c->v, -1.0, 0.0), xlerrNum), "nudft2_direct: zero points give #NUM!");
    free(work);
}

static void check_line_u(HMODULE xll, const char *name, c_line_u_fn cfn, bool type2)
{
    udf_case *c = &g_case;
    double expected[320];
    rm_nufft_complex *work;
    fn_line_u fn = (fn_line_u)load_proc(xll, name);
    case_fill(c, 1, type2, 1);
    case_double_scratch(c);
    work = case_scratch(c);
    if (fn == NULL || work == NULL) {
        free(work);
        return;
    }
    check(cfn(c->points, c->n_points, c->in, c->n_vals, &c->std_s, 1, c->std_p, 1, RM_NUFFT_SIGN_PLUS, g_case_eps,
              c->out_buf, c->n_out, c->var_buf, c->n_out, work, c->scratch, NULL) == RM_NUFFT_OK,
          "line_u: C call");
    case_expect(c, true, expected);
    check(block_equals(fn(&c->p, &c->v, &c->d, 1.0, g_case_eps, (double)c->n_out, (double)c->n_out,
                          (double)c->scratch),
                       (int)c->n_out, 5, expected),
          name);
    check(is_error(fn(&c->p, &c->v, &c->d, 5.0, g_case_eps, (double)c->n_out, (double)c->n_out, (double)c->scratch),
                   xlerrNum),
          "line_u: sign 5 gives #NUM!");
    free(work);
}

static void check_grid(HMODULE xll, const char *name, c_grid_fn cfn, size_t dims, bool type2)
{
    udf_case *c = &g_case;
    double expected[128];
    rm_nufft_complex *work;
    fn_grid_plain fn = (fn_grid_plain)load_proc(xll, name);
    case_fill(c, dims, type2, 1);
    work = case_scratch(c);
    if (fn == NULL || work == NULL) {
        free(work);
        return;
    }
    check(cfn(c->points, c->n_points, c->in, c->n_vals, c->shape, RM_NUFFT_SIGN_PLUS, g_case_eps, c->out_buf,
              c->n_out, work, c->scratch, NULL) == RM_NUFFT_OK,
          "grid: C call");
    case_expect(c, false, expected);
    check(block_equals(fn(&c->p, &c->v, &c->sh, 1.0, g_case_eps, (double)c->n_out, (double)c->scratch),
                       (int)c->n_out, 2, expected),
          name);
    check(is_error(fn(&c->p, &c->v, &c->sh, 1.0, g_case_eps, 0.0, (double)c->scratch), xlerrNum),
          "grid: zero output gives #NUM!");
    free(work);
}

static void check_grid_u(HMODULE xll, const char *name, c_grid_u_fn cfn, size_t dims, bool type2)
{
    udf_case *c = &g_case;
    double expected[320];
    rm_nufft_complex *work;
    fn_grid_u fn = (fn_grid_u)load_proc(xll, name);
    case_fill(c, dims, type2, 1);
    work = case_scratch(c);
    if (fn == NULL || work == NULL) {
        free(work);
        return;
    }
    check(cfn(c->points, c->n_points, c->in, c->n_vals, &c->std_s, 1, c->std_p, 1, c->shape, RM_NUFFT_SIGN_MINUS,
              g_case_eps, c->out_buf, c->n_out, c->var_buf, c->n_out, work, c->scratch, NULL) == RM_NUFFT_OK,
          "grid_u: C call");
    case_expect(c, true, expected);
    check(block_equals(fn(&c->p, &c->v, &c->sh, &c->d, -1.0, g_case_eps, (double)c->n_out, (double)c->scratch),
                       (int)c->n_out, 5, expected),
          name);
    check(is_error(fn(&c->p, &c->v, &c->sh, &c->d, 0.0, g_case_eps, (double)c->n_out, (double)c->scratch), xlerrNum),
          "grid_u: sign 0 gives #NUM!");
    free(work);
}

static void check_batch(HMODULE xll, const char *name, c_batch_fn cfn, bool type2)
{
    udf_case *c = &g_case;
    double expected[128];
    rm_nufft_complex *work;
    size_t order[8];
    fn_batch fn = (fn_batch)load_proc(xll, name);
    case_fill(c, 1, type2, 2);
    work = case_scratch(c);
    if (fn == NULL || work == NULL) {
        free(work);
        return;
    }
    check(cfn(c->points, c->n_points, c->in, c->n_vals, 2, RM_NUFFT_SIGN_PLUS, g_case_eps, RM_NUFFT_ORDER_FFT,
              c->out_buf, c->n_out, order, 8, work, c->scratch, NULL) == RM_NUFFT_OK,
          "batch: C call");
    case_expect(c, false, expected);
    check(block_equals(fn(&c->p, &c->v, &c->set, (double)c->n_out, (double)c->scratch), (int)c->n_out, 2, expected),
          name);
    c->setup[3] = 2.0;
    make_block(&c->set, c->cset, c->setup, 1, 4);
    check(is_error(fn(&c->p, &c->v, &c->set, (double)c->n_out, (double)c->scratch), xlerrNum),
          "batch: order 2 gives #NUM!");
    free(work);
}

static void check_batch_u(HMODULE xll, const char *name, c_batch_u_fn cfn, bool type2)
{
    udf_case *c = &g_case;
    double expected[320];
    rm_nufft_complex *work;
    size_t order[8];
    fn_batch_u fn = (fn_batch_u)load_proc(xll, name);
    case_fill(c, 1, type2, 2);
    case_double_scratch(c);
    const size_t half = c->n_out < 2U ? 1U : c->n_out / 2U;
    const double half_d = (double)half;
    work = case_scratch(c);
    if (fn == NULL || work == NULL) {
        free(work);
        return;
    }
    /* The uncertainty functions need the rising mode order: setup column 4 is 0. */
    c->setup[3] = 0.0;
    make_block(&c->set, c->cset, c->setup, 1, 4);
    check(cfn(c->points, c->n_points, c->in, c->n_vals, &c->std_s, 1, c->std_p, 1, 2, RM_NUFFT_SIGN_PLUS,
              g_case_eps, RM_NUFFT_ORDER_RISING, c->out_buf, c->n_out, c->var_buf, half, order, 8, work, c->scratch,
              NULL) == RM_NUFFT_OK,
          "batch_u: C call");
    case_expect(c, true, expected);
    for (size_t i = 0; i < c->n_out; i++) {
        expected[(5U * i) + 2U] = c->var_buf[i % half].re;
        expected[(5U * i) + 3U] = c->var_buf[i % half].im;
        expected[(5U * i) + 4U] = c->var_buf[i % half].covariance;
    }
    check(block_equals(fn(&c->p, &c->v, &c->d, &c->set, (double)c->n_out, half_d, (double)c->scratch),
                       (int)c->n_out, 5, expected),
          name);
    c->setup[1] = 3.0;
    make_block(&c->set, c->cset, c->setup, 1, 4);
    check(is_error(fn(&c->p, &c->v, &c->d, &c->set, (double)c->n_out, half_d, (double)c->scratch),
                   xlerrNum),
          "batch_u: sign 3 gives #NUM!");
    free(work);
}

/* ---- Checks of the length and type 3 UDFs ---- */

static void check_lengths(HMODULE xll)
{
    XLOPER12 *(*len)(double, double) = (XLOPER12 * (*)(double, double))load_proc(xll, "xll_scratch_len");
    XLOPER12 *(*glen2)(XLOPER12 *, double) = (XLOPER12 * (*)(XLOPER12 *, double))load_proc(xll, "xll_grid_scratch_len_2d");
    XLOPER12 *(*glen3)(XLOPER12 *, double) = (XLOPER12 * (*)(XLOPER12 *, double))load_proc(xll, "xll_grid_scratch_len_3d");
    XLOPER12 cells[3];
    XLOPER12 shape;
    const double dims[3] = {4.0, 5.0, 6.0};
    const size_t shape_c[3] = {4U, 5U, 6U};
    size_t want = 0;
    if (len == NULL || glen2 == NULL || glen3 == NULL) {
        return;
    }
    check(rm_nufft_scratch_len(16U, 1e-6, &want, NULL) == RM_NUFFT_OK, "len: C call");
    check(block_equals(len(16.0, 1e-6), 1, 1, (const double[1]){(double)want}), "xll_scratch_len");
    check(is_error(len(-1.0, 1e-6), xlerrNum), "len: negative count gives #NUM!");
    make_block(&shape, cells, dims, 1, 2);
    check(rm_nufft_grid_scratch_len_2d(shape_c, 1e-6, &want, NULL) == RM_NUFFT_OK, "glen2: C call");
    check(block_equals(glen2(&shape, 1e-6), 1, 1, (const double[1]){(double)want}), "xll_grid_scratch_len_2d");
    check(is_error(glen3(&shape, 1e-6), xlerrValue), "glen3: two numbers give #VALUE!");
    make_block(&shape, cells, dims, 1, 3);
    check(rm_nufft_grid_scratch_len_3d(shape_c, 1e-6, &want, NULL) == RM_NUFFT_OK, "glen3: C call");
    check(block_equals(glen3(&shape, 1e-6), 1, 1, (const double[1]){(double)want}), "xll_grid_scratch_len_3d");
}

typedef XLOPER12 *(*fn_len3)(XLOPER12 *, XLOPER12 *, double);
typedef XLOPER12 *(*fn_t3)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double, double);
typedef XLOPER12 *(*fn_t3_u)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double, double);
typedef int32_t (*c_len3_fn)(const double *, size_t, const double *, size_t, double, size_t *, rm_nufft_error *);
typedef int32_t (*c_t3_fn)(const double *, size_t, const rm_nufft_complex *, size_t, const double *, size_t, int32_t,
                           double, rm_nufft_complex *, size_t, rm_nufft_complex *, size_t, rm_nufft_error *);
typedef int32_t (*c_t3_u_fn)(const double *, size_t, const rm_nufft_complex *, size_t, const rm_nufft_complex *, size_t,
                             const double *, size_t, const double *, size_t, int32_t, double, rm_nufft_complex *,
                             size_t, rm_nufft_complex_variance *, size_t, rm_nufft_complex *, size_t,
                             rm_nufft_error *);

static void check_type3(HMODULE xll, size_t dims, c_len3_fn clen, c_t3_fn ct3, c_t3_u_fn ct3u)
{
    enum { NP = 4, NT = 3, MAXD = 3 };
    char name[TEXT_MAX];
    double pts[NP * MAXD] = {0};
    double tgt[NT * MAXD] = {0};
    double str[NP * 2] = {0};
    const double sd[1] = {0.25};
    double std_p[MAXD] = {0.0, 0.0, 0.0};
    rm_nufft_complex in[NP];
    rm_nufft_complex std_s = {0.25, 0.25};
    rm_nufft_complex out[NT];
    rm_nufft_complex_variance var[NT];
    rm_nufft_complex *work;
    XLOPER12 cp[NP * MAXD];
    XLOPER12 ct[NT * MAXD];
    XLOPER12 cs[NP * 2];
    XLOPER12 cd[1];
    XLOPER12 p;
    XLOPER12 t;
    XLOPER12 v;
    XLOPER12 d;
    double expected[NT * 5] = {0};
    size_t scratch = 0;
    fn_len3 flen;
    fn_t3 f3;
    fn_t3_u f3u;
    const double eps = 1e-6;
    for (size_t i = 0; i < NP * dims; i++) {
        pts[i] = 0.3 * (double)i - 1.0;
    }
    for (size_t i = 0; i < NT * dims; i++) {
        tgt[i] = 0.7 * (double)i - 1.5;
    }
    for (size_t i = 0; i < NP; i++) {
        in[i].re = 1.0 + (double)i;
        in[i].im = 0.5 - (double)i;
        str[2U * i] = in[i].re;
        str[(2U * i) + 1U] = in[i].im;
    }
    make_block(&p, cp, pts, (int)(NP * dims), 1);
    make_block(&t, ct, tgt, (int)(NT * dims), 1);
    make_block(&v, cs, str, NP, 2);
    make_block(&d, cd, sd, 1, 1);
    (void)snprintf(name, sizeof name, "xll_nufft3_scratch_len_%ud", (unsigned)dims);
    flen = (fn_len3)load_proc(xll, name);
    (void)snprintf(name, sizeof name, "xll_nufft3_%ud", (unsigned)dims);
    f3 = (fn_t3)load_proc(xll, name);
    (void)snprintf(name, sizeof name, "xll_nufft3_%ud_u", (unsigned)dims);
    f3u = (fn_t3_u)load_proc(xll, name);
    if (flen == NULL || f3 == NULL || f3u == NULL) {
        return;
    }
    check(clen(pts, NP, tgt, NT, eps, &scratch, NULL) == RM_NUFFT_OK, "type3: length C call");
    check(block_equals(flen(&p, &t, eps), 1, 1, (const double[1]){(double)scratch}), "type3: scratch length");
    work = calloc(scratch == 0U ? 1U : scratch, sizeof *work);
    if (work == NULL) {
        return;
    }
    check(ct3(pts, NP, in, NP, tgt, NT, RM_NUFFT_SIGN_PLUS, eps, out, NT, work, scratch, NULL) == RM_NUFFT_OK,
          "type3: C call");
    for (size_t i = 0; i < NT; i++) {
        expected[2U * i] = out[i].re;
        expected[(2U * i) + 1U] = out[i].im;
    }
    check(block_equals(f3(&p, &v, &t, 1.0, eps, (double)NT, (double)scratch), NT, 2, expected), "type3: plain");
    check(is_error(f3(&p, &v, &t, 1.0, eps, 0.0, (double)scratch), xlerrNum), "type3: zero output gives #NUM!");
    check(ct3u(pts, NP, in, NP, &std_s, 1U, std_p, 1U, tgt, NT, RM_NUFFT_SIGN_MINUS, eps, out, NT, var, NT, work,
               scratch, NULL) == RM_NUFFT_OK,
          "type3_u: C call");
    for (size_t i = 0; i < NT; i++) {
        expected[5U * i] = out[i].re;
        expected[(5U * i) + 1U] = out[i].im;
        expected[(5U * i) + 2U] = var[i].re;
        expected[(5U * i) + 3U] = var[i].im;
        expected[(5U * i) + 4U] = var[i].covariance;
    }
    check(block_equals(f3u(&p, &v, &t, &d, -1.0, eps, (double)NT, (double)scratch), NT, 5, expected), "type3: variance");
    check(is_error(f3u(&p, &v, &t, &d, 0.0, eps, (double)NT, (double)scratch), xlerrNum), "type3_u: sign 0 gives #NUM!");
    free(work);
}

static void check_part2(HMODULE xll)
{
    check_lengths(xll);
    check_type3(xll, 1U, rm_nufft_nufft3_scratch_len_1d, rm_nufft_nufft3_1d, rm_nufft_nufft3_1d_u);
    check_type3(xll, 2U, rm_nufft_nufft3_scratch_len_2d, rm_nufft_nufft3_2d, rm_nufft_nufft3_2d_u);
    check_type3(xll, 3U, rm_nufft_nufft3_scratch_len_3d, rm_nufft_nufft3_3d, rm_nufft_nufft3_3d_u);
    check_scope();
    check_type2_plain(xll);
    check_line_u(xll, "xll_nufft1_u", rm_nufft_nufft1_u, false);
    check_line_u(xll, "xll_nufft2_u", rm_nufft_nufft2_u, true);
    check_grid(xll, "xll_nufft1_2d", rm_nufft_nufft1_2d, 2, false);
    check_grid(xll, "xll_nufft2_2d", rm_nufft_nufft2_2d, 2, true);
    check_grid(xll, "xll_nufft1_3d", rm_nufft_nufft1_3d, 3, false);
    check_grid(xll, "xll_nufft2_3d", rm_nufft_nufft2_3d, 3, true);
    check_grid_u(xll, "xll_nufft1_2d_u", rm_nufft_nufft1_2d_u, 2, false);
    check_grid_u(xll, "xll_nufft2_2d_u", rm_nufft_nufft2_2d_u, 2, true);
    check_grid_u(xll, "xll_nufft1_3d_u", rm_nufft_nufft1_3d_u, 3, false);
    check_grid_u(xll, "xll_nufft2_3d_u", rm_nufft_nufft2_3d_u, 3, true);
    check_batch(xll, "xll_nufft1_batch", rm_nufft_nufft1_batch, false);
    check_batch(xll, "xll_nufft2_batch", rm_nufft_nufft2_batch, true);
    check_batch_u(xll, "xll_nufft1_batch_u", rm_nufft_nufft1_batch_u, false);
    check_batch_u(xll, "xll_nufft2_batch_u", rm_nufft_nufft2_batch_u, true);
}

/* The replay of the results file: replay.c is a second source file of this program. */
// NOLINTNEXTLINE(bugprone-suspicious-include): the replay is part of the harness unit
#include "replay.c"

/* The check of the user document: docs.c is a third source file of this program. */
// NOLINTNEXTLINE(bugprone-suspicious-include): the document check is part of the harness unit
#include "docs.c"

static void check_manager_info(HMODULE xll)
{
    XLOPER12 *(*info)(XLOPER12 *) = (XLOPER12 * (*)(XLOPER12 *))load_proc(xll, "xlAddInManagerInfo12");
    XLOPER12 ask;
    char name[TEXT_MAX];
    const XLOPER12 *r;
    if (info == NULL) {
        return;
    }
    memset(&ask, 0, sizeof ask);
    ask.xltype = xltypeNum;
    ask.val.num = 1.0;
    r = info(&ask);
    to_text(r, name, sizeof name);
    check(strcmp(name, "ricemath nufft") == 0, "xlAddInManagerInfo12 gives the name");
    ask.val.num = 2.0;
    check(is_error(info(&ask), xlerrValue), "xlAddInManagerInfo12 refuses another action");
}

int main(int argc, char **argv)
{
    wchar_t path[MAX_PATH];
    wchar_t full[MAX_PATH];
    HMODULE xll;
    int (*open_fn)(void);
    int (*close_fn)(void);
    if (argc < 4) {
        (void)fprintf(stderr, "usage: harness <xll> <results.tsv> <fixtures dir>\n");
        return 2;
    }
    if (MultiByteToWideChar(CP_ACP, 0, argv[1], -1, path, MAX_PATH) == 0 ||
        GetFullPathNameW(path, MAX_PATH, full, NULL) == 0U) {
        (void)fprintf(stderr, "bad path\n");
        return 2;
    }
    xll = LoadLibraryW(full);
    if (xll == NULL) {
        (void)fprintf(stderr, "cannot load the XLL, error %lu\n", (unsigned long)GetLastError());
        return 1;
    }
    open_fn = (int (*)(void))(void (*)(void))GetProcAddress(xll, "xlAutoOpen");
    close_fn = (int (*)(void))(void (*)(void))GetProcAddress(xll, "xlAutoClose");
    check(open_fn != NULL && close_fn != NULL, "xlAutoOpen and xlAutoClose are exported");
    if (open_fn != NULL) {
        check(open_fn() == 1, "xlAutoOpen returns 1");
        check_registration();
        check_polar(xll);
        check_nudft(xll);
        check_line(xll);
        check_part2(xll);
        run_replay(xll, argv[2]);
        check_docs(xll);
        check_manager_info(xll);
    }
    if (close_fn != NULL) {
        check(close_fn() == 1, "xlAutoClose returns 1");
    }
    (void)printf("harness: %d checks, %d failures\n", g_checks, g_failures);
    return g_failures == 0 ? 0 : 1;
}
