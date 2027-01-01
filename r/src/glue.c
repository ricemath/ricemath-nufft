/* R glue for the C library of ricemath-nufft. The body is written once (body.h) and built
   for double and for float. Written from capi/include/ricemath_nufft.h only. */
#include <string.h>
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include "ricemath_nufft.h"

#define CAT_(a, b) a##b
#define CAT(a, b) CAT_(a, b)

static SEXP mk_result(int st, const rm_nufft_error *e, SEXP out, SEXP var)
{
    SEXP res = PROTECT(allocVector(VECSXP, 6));
    SEXP nm = PROTECT(allocVector(STRSXP, 6));
    const char *names[6] = {"status", "out", "variance", "name", "reason", "numbers"};
    for (int i = 0; i < 6; i++) { SET_STRING_ELT(nm, i, mkChar(names[i])); }
    setAttrib(res, R_NamesSymbol, nm);
    SET_VECTOR_ELT(res, 0, ScalarInteger(st));
    SET_VECTOR_ELT(res, 1, out);
    SET_VECTOR_ELT(res, 2, var);
    if (st != 0) {
        SEXP nums = PROTECT(allocVector(REALSXP, 2));
        REAL(nums)[0] = (double) e->expected;
        REAL(nums)[1] = (double) e->found;
        SET_VECTOR_ELT(res, 3, mkString(e->name));
        SET_VECTOR_ELT(res, 4, mkString(e->reason));
        SET_VECTOR_ELT(res, 5, nums);
        UNPROTECT(1);
    }
    UNPROTECT(2);
    return res;
}

/* Explicit C entry points keep both precision mappings visible to coverage checks. */
#define F_grid_scratch_len_2d rm_nufft_grid_scratch_len_2d
#define F_grid_scratch_len_3d rm_nufft_grid_scratch_len_3d
#define F_nudft1_direct rm_nufft_nudft1_direct
#define F_nudft1_direct_u rm_nufft_nudft1_direct_u
#define F_nudft2_direct rm_nufft_nudft2_direct
#define F_nufft1 rm_nufft_nufft1
#define F_nufft1_2d rm_nufft_nufft1_2d
#define F_nufft1_2d_u rm_nufft_nufft1_2d_u
#define F_nufft1_3d rm_nufft_nufft1_3d
#define F_nufft1_3d_u rm_nufft_nufft1_3d_u
#define F_nufft1_batch rm_nufft_nufft1_batch
#define F_nufft1_batch_u rm_nufft_nufft1_batch_u
#define F_nufft1_u rm_nufft_nufft1_u
#define F_nufft2 rm_nufft_nufft2
#define F_nufft2_2d rm_nufft_nufft2_2d
#define F_nufft2_2d_u rm_nufft_nufft2_2d_u
#define F_nufft2_3d rm_nufft_nufft2_3d
#define F_nufft2_3d_u rm_nufft_nufft2_3d_u
#define F_nufft2_batch rm_nufft_nufft2_batch
#define F_nufft2_batch_u rm_nufft_nufft2_batch_u
#define F_nufft2_u rm_nufft_nufft2_u
#define F_nufft3_1d rm_nufft_nufft3_1d
#define F_nufft3_1d_u rm_nufft_nufft3_1d_u
#define F_nufft3_2d rm_nufft_nufft3_2d
#define F_nufft3_2d_u rm_nufft_nufft3_2d_u
#define F_nufft3_3d rm_nufft_nufft3_3d
#define F_nufft3_3d_u rm_nufft_nufft3_3d_u
#define F_nufft3_scratch_len_1d rm_nufft_nufft3_scratch_len_1d
#define F_nufft3_scratch_len_2d rm_nufft_nufft3_scratch_len_2d
#define F_nufft3_scratch_len_3d rm_nufft_nufft3_scratch_len_3d
#define F_polar rm_nufft_polar
#define F_scratch_len rm_nufft_scratch_len

#define T double
#define SUF
#define PS _d
#include "body.h"
#undef T
#undef SUF
#undef PS

#define F_grid_scratch_len_2d rm_nufft_grid_scratch_len_2d_f32
#define F_grid_scratch_len_3d rm_nufft_grid_scratch_len_3d_f32
#define F_nudft1_direct rm_nufft_nudft1_direct_f32
#define F_nudft1_direct_u rm_nufft_nudft1_direct_u_f32
#define F_nudft2_direct rm_nufft_nudft2_direct_f32
#define F_nufft1 rm_nufft_nufft1_f32
#define F_nufft1_2d rm_nufft_nufft1_2d_f32
#define F_nufft1_2d_u rm_nufft_nufft1_2d_u_f32
#define F_nufft1_3d rm_nufft_nufft1_3d_f32
#define F_nufft1_3d_u rm_nufft_nufft1_3d_u_f32
#define F_nufft1_batch rm_nufft_nufft1_batch_f32
#define F_nufft1_batch_u rm_nufft_nufft1_batch_u_f32
#define F_nufft1_u rm_nufft_nufft1_u_f32
#define F_nufft2 rm_nufft_nufft2_f32
#define F_nufft2_2d rm_nufft_nufft2_2d_f32
#define F_nufft2_2d_u rm_nufft_nufft2_2d_u_f32
#define F_nufft2_3d rm_nufft_nufft2_3d_f32
#define F_nufft2_3d_u rm_nufft_nufft2_3d_u_f32
#define F_nufft2_batch rm_nufft_nufft2_batch_f32
#define F_nufft2_batch_u rm_nufft_nufft2_batch_u_f32
#define F_nufft2_u rm_nufft_nufft2_u_f32
#define F_nufft3_1d rm_nufft_nufft3_1d_f32
#define F_nufft3_1d_u rm_nufft_nufft3_1d_u_f32
#define F_nufft3_2d rm_nufft_nufft3_2d_f32
#define F_nufft3_2d_u rm_nufft_nufft3_2d_u_f32
#define F_nufft3_3d rm_nufft_nufft3_3d_f32
#define F_nufft3_3d_u rm_nufft_nufft3_3d_u_f32
#define F_nufft3_scratch_len_1d rm_nufft_nufft3_scratch_len_1d_f32
#define F_nufft3_scratch_len_2d rm_nufft_nufft3_scratch_len_2d_f32
#define F_nufft3_scratch_len_3d rm_nufft_nufft3_scratch_len_3d_f32
#define F_polar rm_nufft_polar_f32
#define F_scratch_len rm_nufft_scratch_len_f32

#define T float
#define SUF _f32
#define PS _f
#include "body.h"
#undef T
#undef SUF
#undef PS

SEXP rm_run(SEXP prec, SEXP kind, SEXP dim, SEXP u, SEXP points, SEXP vals, SEXP sdv, SEXP sdp,
            SEXP aux, SEXP sign, SEXP eps, SEXP count, SEXP mo, SEXP outn, SEXP varn, SEXP scn)
{
    int k = asInteger(kind), d = asInteger(dim), uu = asInteger(u), sg = asInteger(sign);
    int m = asInteger(mo);
    size_t c = (size_t) asReal(count), o = (size_t) asReal(outn), v = (size_t) asReal(varn);
    size_t s = (size_t) asReal(scn);
    if (asInteger(prec) == 32) {
        return run_f(k, d, uu, points, vals, sdv, sdp, aux, sg, asReal(eps), c, m, o, v, s);
    }
    return run_d(k, d, uu, points, vals, sdv, sdp, aux, sg, asReal(eps), c, m, o, v, s);
}

SEXP rm_scratch(SEXP prec, SEXP kind, SEXP dim, SEXP eps, SEXP n, SEXP shape, SEXP points,
                SEXP targets)
{
    if (asInteger(prec) == 32) {
        return scratch_f(asInteger(kind), asInteger(dim), asReal(eps), asReal(n), shape, points, targets);
    }
    return scratch_d(asInteger(kind), asInteger(dim), asReal(eps), asReal(n), shape, points, targets);
}

SEXP rm_polar(SEXP prec, SEXP re, SEXP im, SEXP vre, SEXP vim, SEXP cov)
{
    if (asInteger(prec) == 32) {
        return polar_f(asReal(re), asReal(im), asReal(vre), asReal(vim), asReal(cov));
    }
    return polar_d(asReal(re), asReal(im), asReal(vre), asReal(vim), asReal(cov));
}

static const R_CallMethodDef calls[] = {
    {"rm_run", (DL_FUNC) &rm_run, 16},
    {"rm_scratch", (DL_FUNC) &rm_scratch, 8},
    {"rm_polar", (DL_FUNC) &rm_polar, 6},
    {NULL, NULL, 0}
};

void R_init_ricemathnufft(DllInfo *info)
{
    R_registerRoutines(info, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(info, FALSE);
}
