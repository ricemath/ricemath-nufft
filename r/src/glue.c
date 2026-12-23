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

#define T double
#define SUF
#define PS _d
#include "body.h"
#undef T
#undef SUF
#undef PS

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
