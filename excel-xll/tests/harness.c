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
        check_manager_info(xll);
    }
    if (close_fn != NULL) {
        check(close_fn() == 1, "xlAutoClose returns 1");
    }
    (void)printf("harness: %d checks, %d failures\n", g_checks, g_failures);
    return g_failures == 0 ? 0 : 1;
}
