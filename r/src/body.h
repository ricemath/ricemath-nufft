/* Template: T is double or float, SUF is "" or "_f32", PS names the copy. */
#define F(name) CAT(F_, name)
#define TY(name) CAT(name, SUF)
#define FN(name) CAT(name, PS)
#define CPX TY(rm_nufft_complex)
#define VAR TY(rm_nufft_complex_variance)

static T *FN(reals)(SEXP x)
{
    size_t n = (size_t) XLENGTH(x);
    T *p = (T *) R_alloc(n + 1, sizeof(T));
    const double *d = REAL(x);
    for (size_t i = 0; i < n; i++) { p[i] = (T) d[i]; }
    return p;
}

static CPX *FN(cplx)(SEXP x)
{
    size_t n = (size_t) XLENGTH(x);
    CPX *p = (CPX *) R_alloc(n + 1, sizeof(CPX));
    const Rcomplex *c = COMPLEX(x);
    for (size_t i = 0; i < n; i++) { p[i].re = (T) c[i].r; p[i].im = (T) c[i].i; }
    return p;
}

static SEXP FN(run)(int kind, int dim, int u, SEXP points, SEXP vals, SEXP sdv, SEXP sdp,
                    SEXP aux, int sign, double epsd, size_t count, int mo, size_t outn,
                    size_t varn, size_t scn)
{
    rm_nufft_error err;
    memset(&err, 0, sizeof err);
    T eps = (T) epsd;
    size_t dd = dim > 0 ? (size_t) dim : 1;
    size_t np = (size_t) XLENGTH(points) / dd;
    const T *p = FN(reals)(points);
    size_t nv = (size_t) XLENGTH(vals);
    const CPX *v = FN(cplx)(vals);
    const CPX *sv = NULL;
    const T *sp = NULL;
    size_t nsv = 0, nsp = 0;
    if (u) {
        sv = FN(cplx)(sdv);
        nsv = (size_t) XLENGTH(sdv);
        sp = FN(reals)(sdp);
        nsp = (size_t) XLENGTH(sdp) / dd;
    }
    size_t sh[3] = {0, 0, 0};
    const T *tg = NULL;
    size_t nt = 0;
    if (kind == 5 || kind == 6) {
        for (int i = 0; i < dim && i < 3; i++) { sh[i] = (size_t) REAL(aux)[i]; }
    } else if (kind == 7) {
        tg = FN(reals)(aux);
        nt = (size_t) XLENGTH(aux) / dd;
    }
    CPX *out = (CPX *) R_alloc(outn + 1, sizeof(CPX));
    memset(out, 0, (outn + 1) * sizeof(CPX));
    VAR *var = (VAR *) R_alloc(varn + 1, sizeof(VAR));
    memset(var, 0, (varn + 1) * sizeof(VAR));
    CPX *sc = (CPX *) R_alloc(scn + 1, sizeof(CPX));
    memset(sc, 0, (scn + 1) * sizeof(CPX));
    size_t *ord = (size_t *) R_alloc(np + 1, sizeof(size_t));
    memset(ord, 0, (np + 1) * sizeof(size_t));
    size_t nord = np;
    int st = RM_NUFFT_INVALID_INPUT;
#define A_P p, np
#define A_V v, nv
#define A_U sv, nsv, sp, nsp
#define A_O out, outn
#define A_W var, varn
#define A_SC sc, scn
#define A_ER &err
    switch (kind) {
    case 1:
        st = u ? F(nudft1_direct_u)(A_P, A_V, A_U, sign, A_O, A_W, A_ER)
               : F(nudft1_direct)(A_P, A_V, sign, A_O, A_ER);
        break;
    case 2:
        st = F(nudft2_direct)(A_P, A_V, sign, A_O, A_ER);
        break;
    case 3:
        st = u ? F(nufft1_u)(A_P, A_V, A_U, sign, eps, A_O, A_W, A_SC, A_ER)
               : F(nufft1)(A_P, A_V, sign, eps, A_O, A_SC, A_ER);
        break;
    case 4:
        st = u ? F(nufft2_u)(A_P, A_V, A_U, sign, eps, A_O, A_W, A_SC, A_ER)
               : F(nufft2)(A_P, A_V, sign, eps, A_O, A_SC, A_ER);
        break;
    case 5:
        if (dim == 2) {
            st = u ? F(nufft1_2d_u)(A_P, A_V, A_U, sh, sign, eps, A_O, A_W, A_SC, A_ER)
                   : F(nufft1_2d)(A_P, A_V, sh, sign, eps, A_O, A_SC, A_ER);
        } else if (dim == 3) {
            st = u ? F(nufft1_3d_u)(A_P, A_V, A_U, sh, sign, eps, A_O, A_W, A_SC, A_ER)
                   : F(nufft1_3d)(A_P, A_V, sh, sign, eps, A_O, A_SC, A_ER);
        }
        break;
    case 6:
        if (dim == 2) {
            st = u ? F(nufft2_2d_u)(A_P, A_V, A_U, sh, sign, eps, A_O, A_W, A_SC, A_ER)
                   : F(nufft2_2d)(A_P, A_V, sh, sign, eps, A_O, A_SC, A_ER);
        } else if (dim == 3) {
            st = u ? F(nufft2_3d_u)(A_P, A_V, A_U, sh, sign, eps, A_O, A_W, A_SC, A_ER)
                   : F(nufft2_3d)(A_P, A_V, sh, sign, eps, A_O, A_SC, A_ER);
        }
        break;
    case 7:
        if (dim == 1) {
            st = u ? F(nufft3_1d_u)(A_P, A_V, A_U, tg, nt, sign, eps, A_O, A_W, A_SC, A_ER)
                   : F(nufft3_1d)(A_P, A_V, tg, nt, sign, eps, A_O, A_SC, A_ER);
        } else if (dim == 2) {
            st = u ? F(nufft3_2d_u)(A_P, A_V, A_U, tg, nt, sign, eps, A_O, A_W, A_SC, A_ER)
                   : F(nufft3_2d)(A_P, A_V, tg, nt, sign, eps, A_O, A_SC, A_ER);
        } else if (dim == 3) {
            st = u ? F(nufft3_3d_u)(A_P, A_V, A_U, tg, nt, sign, eps, A_O, A_W, A_SC, A_ER)
                   : F(nufft3_3d)(A_P, A_V, tg, nt, sign, eps, A_O, A_SC, A_ER);
        }
        break;
    case 8:
        st = u ? F(nufft1_batch_u)(A_P, A_V, A_U, count, sign, eps, mo, A_O, A_W, ord, nord, A_SC, A_ER)
               : F(nufft1_batch)(A_P, A_V, count, sign, eps, mo, A_O, ord, nord, A_SC, A_ER);
        break;
    case 9:
        st = u ? F(nufft2_batch_u)(A_P, A_V, A_U, count, sign, eps, mo, A_O, A_W, ord, nord, A_SC, A_ER)
               : F(nufft2_batch)(A_P, A_V, count, sign, eps, mo, A_O, ord, nord, A_SC, A_ER);
        break;
    default:
        break;
    }
#undef A_P
#undef A_V
#undef A_U
#undef A_O
#undef A_W
#undef A_SC
#undef A_ER
    if (st != 0) { return mk_result(st, &err, R_NilValue, R_NilValue); }
    SEXP ro = PROTECT(allocVector(CPLXSXP, (R_xlen_t) outn));
    for (size_t i = 0; i < outn; i++) {
        COMPLEX(ro)[i].r = (double) out[i].re;
        COMPLEX(ro)[i].i = (double) out[i].im;
    }
    SEXP rv = R_NilValue;
    if (u) {
        rv = PROTECT(allocMatrix(REALSXP, (int) varn, 3));
        for (size_t i = 0; i < varn; i++) {
            REAL(rv)[i] = (double) var[i].re;
            REAL(rv)[varn + i] = (double) var[i].im;
            REAL(rv)[2 * varn + i] = (double) var[i].covariance;
        }
    }
    SEXP res = mk_result(0, &err, ro, rv);
    UNPROTECT(u ? 2 : 1);
    return res;
}

static SEXP FN(scratch)(int kind, int dim, double epsd, double n, SEXP shape, SEXP points,
                        SEXP targets)
{
    rm_nufft_error err;
    memset(&err, 0, sizeof err);
    T eps = (T) epsd;
    size_t len = 0;
    int st = RM_NUFFT_INVALID_INPUT;
    if (kind == 1) {
        st = F(scratch_len)((size_t) n, eps, &len, &err);
    } else if (kind == 2) {
        size_t sh[3] = {0, 0, 0};
        for (int i = 0; i < dim && i < 3; i++) { sh[i] = (size_t) REAL(shape)[i]; }
        st = dim == 2 ? F(grid_scratch_len_2d)(sh, eps, &len, &err)
                      : F(grid_scratch_len_3d)(sh, eps, &len, &err);
    } else {
        size_t dd = dim > 0 ? (size_t) dim : 1;
        const T *p = FN(reals)(points);
        const T *t = FN(reals)(targets);
        size_t np = (size_t) XLENGTH(points) / dd, nt = (size_t) XLENGTH(targets) / dd;
        if (dim == 1) {
            st = F(nufft3_scratch_len_1d)(p, np, t, nt, eps, &len, &err);
        } else if (dim == 2) {
            st = F(nufft3_scratch_len_2d)(p, np, t, nt, eps, &len, &err);
        } else {
            st = F(nufft3_scratch_len_3d)(p, np, t, nt, eps, &len, &err);
        }
    }
    if (st != 0) { return mk_result(st, &err, R_NilValue, R_NilValue); }
    SEXP ro = PROTECT(ScalarReal((double) len));
    SEXP res = mk_result(0, &err, ro, R_NilValue);
    UNPROTECT(1);
    return res;
}

static SEXP FN(polar)(double re, double im, double vre, double vim, double cov)
{
    rm_nufft_error err;
    memset(&err, 0, sizeof err);
    CPX v;
    VAR vr;
    TY(rm_nufft_polar_value) o;
    memset(&o, 0, sizeof o);
    v.re = (T) re; v.im = (T) im;
    vr.re = (T) vre; vr.im = (T) vim; vr.covariance = (T) cov;
    int st = F(polar)(v, vr, &o, &err);
    if (st != 0) { return mk_result(st, &err, R_NilValue, R_NilValue); }
    SEXP ro = PROTECT(allocVector(REALSXP, 4));
    REAL(ro)[0] = (double) o.amplitude;
    REAL(ro)[1] = (double) o.amplitude_std_dev;
    REAL(ro)[2] = (double) o.phase;
    REAL(ro)[3] = (double) o.phase_std_dev;
    SEXP res = mk_result(0, &err, ro, R_NilValue);
    UNPROTECT(1);
    return res;
}

#undef F
#undef TY
#undef FN
#undef CPX
#undef VAR

/* Each precision supplies its own C entry points. */
#undef F_grid_scratch_len_2d
#undef F_grid_scratch_len_3d
#undef F_nudft1_direct
#undef F_nudft1_direct_u
#undef F_nudft2_direct
#undef F_nufft1
#undef F_nufft1_2d
#undef F_nufft1_2d_u
#undef F_nufft1_3d
#undef F_nufft1_3d_u
#undef F_nufft1_batch
#undef F_nufft1_batch_u
#undef F_nufft1_u
#undef F_nufft2
#undef F_nufft2_2d
#undef F_nufft2_2d_u
#undef F_nufft2_3d
#undef F_nufft2_3d_u
#undef F_nufft2_batch
#undef F_nufft2_batch_u
#undef F_nufft2_u
#undef F_nufft3_1d
#undef F_nufft3_1d_u
#undef F_nufft3_2d
#undef F_nufft3_2d_u
#undef F_nufft3_3d
#undef F_nufft3_3d_u
#undef F_nufft3_scratch_len_1d
#undef F_nufft3_scratch_len_2d
#undef F_nufft3_scratch_len_3d
#undef F_polar
#undef F_scratch_len
