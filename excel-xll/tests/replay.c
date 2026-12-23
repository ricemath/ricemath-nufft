/* Replay of the results file of the Rust core through the UDFs of the XLL.
 * This file is part of the harness: harness.c includes it after its own helpers.
 * Each R line of the results file has the fields: R, type, number, name:case, arguments, results,
 * status, detail (tab separated). A floating-point number is 16 hexadecimal digits of its bits.
 * An integer is "i" and decimal digits. A slice is "n" and its length, then its elements.
 * A "-" field is none. A line of a function with no registered UDF is counted, not failed.
 * A line with an empty slice is counted: an Excel range has at least one cell. */

#define REPLAY_LINE_MAX 4194304U
#define REPLAY_TOKENS 262144U
#define REPLAY_EPS 1e-12
#define REPLAY_SHOWN 10

typedef XLOPER12 *(*fn_grid)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double, double);

typedef struct {
    const char *fixture;
    const char *procedure;
    int dims; /* 0 polar, 1 line, 2 or 3 grid */
    bool type2;
} replay_map;

static const replay_map g_replay_map[] = {
    {"polar", "xll_polar", 0, false},        {"type1_1d", "xll_nufft1", 1, false},
    {"type2_1d", "xll_nufft2", 1, true},     {"type1_2d", "xll_nufft1_2d", 2, false},
    {"type2_2d", "xll_nufft2_2d", 2, true},  {"type1_3d", "xll_nufft1_3d", 3, false},
    {"type2_3d", "xll_nufft2_3d", 3, true},
};

typedef struct {
    size_t lines;
    size_t replayed;
    size_t not_registered;
    size_t empty_slice;
    size_t differences;
    size_t shown;
} replay_counts;

typedef struct {
    char **tok;
    size_t n;
    size_t pos;
} cursor;

static bool is_registered(const char *procedure)
{
    for (size_t i = 0; i < g_registered_count; i++) {
        if (strcmp(g_registered[i].procedure, procedure) == 0) {
            return true;
        }
    }
    return false;
}

/* Split text at commas in place. Returns the number of tokens. */
static size_t split_commas(char *text, char **tok, size_t max)
{
    size_t n = 0;
    char *p = text;
    while (n < max) {
        tok[n++] = p;
        p = strchr(p, ',');
        if (p == NULL) {
            break;
        }
        *p++ = '\0';
    }
    return n;
}

static bool cur_int(cursor *c, long *out)
{
    if (c->pos >= c->n || c->tok[c->pos][0] != 'i') {
        return false;
    }
    *out = strtol(c->tok[c->pos++] + 1, NULL, 10);
    return true;
}

static double bits_to_double(const char *hex);

/* A shape: the token "n<len>" and len integer tokens "i<digits>", as numbers. The caller frees *out. */
static bool cur_shape(cursor *c, double **out, size_t *len)
{
    size_t n = 0;
    if (c->pos >= c->n || c->tok[c->pos][0] != 'n') {
        return false;
    }
    n = (size_t)strtoul(c->tok[c->pos++] + 1, NULL, 10);
    if (n == 0U || c->pos + n > c->n) {
        return false;
    }
    *out = malloc(n * sizeof **out);
    if (*out == NULL) {
        return false;
    }
    for (size_t i = 0; i < n; i++) {
        long v = 0;
        if (!cur_int(c, &v)) {
            return false;
        }
        (*out)[i] = (double)v;
    }
    *len = n;
    return true;
}

static double bits_to_double(const char *hex)
{
    uint64_t u = strtoull(hex, NULL, 16);
    double d = 0.0;
    memcpy(&d, &u, sizeof d);
    return d;
}

/* A slice of numbers: the token "n<len>" and len elements. The caller frees *out. */
static bool cur_slice(cursor *c, double **out, size_t *len)
{
    size_t n = 0;
    if (c->pos >= c->n || c->tok[c->pos][0] != 'n') {
        return false;
    }
    n = (size_t)strtoul(c->tok[c->pos++] + 1, NULL, 10);
    if (c->pos + n > c->n) {
        return false;
    }
    *out = malloc((n == 0U ? 1U : n) * sizeof **out);
    if (*out == NULL) {
        return false;
    }
    for (size_t i = 0; i < n; i++) {
        (*out)[i] = bits_to_double(c->tok[c->pos++]);
    }
    *len = n;
    return true;
}

/* An operand of one row of n numbers. The cells are freed with free_operand. */
static bool make_operand(XLOPER12 *op, const double *v, size_t n)
{
    XLOPER12 *cells = malloc(n * sizeof *cells);
    if (cells == NULL) {
        return false;
    }
    make_block(op, cells, v, 1, (int)n);
    return true;
}

static void free_operand(XLOPER12 *op)
{
    free(op->val.array.lparray);
}

static int expected_error(long status)
{
    return (status == RM_NUFFT_INVALID_INPUT || status == RM_NUFFT_LENGTH || status == RM_NUFFT_OVERFLOW) ? xlerrNum
                                                                                                          : xlerrValue;
}

static void note_difference(replay_counts *rc, const char *name)
{
    rc->differences++;
    if (rc->shown < (size_t)REPLAY_SHOWN) {
        (void)printf("replay difference: %s\n", name);
        rc->shown++;
    }
}

/* Compare the result of a UDF with the expected numbers or the expected error. */
static bool replay_matches(const XLOPER12 *r, long status, char **res, size_t n_res)
{
    if (status != 0) {
        return is_error(r, expected_error(status));
    }
    if (r == NULL || (r->xltype & xltypeMask) != xltypeMulti || r->val.array.rows <= 0 || r->val.array.columns <= 0 ||
        (size_t)r->val.array.rows * (size_t)r->val.array.columns != n_res) {
        return false;
    }
    for (size_t i = 0; i < n_res; i++) {
        if (!same_bits(r->val.array.lparray[i].val.num, bits_to_double(res[i]))) {
            return false;
        }
    }
    return true;
}

/* The scratch length for the fast transforms of the row. */
static size_t replay_scratch(int dims, const double *shape, size_t n_modes)
{
    size_t len = 0;
    size_t sh[3] = {0, 0, 0};
    for (int i = 0; i < dims && dims > 1; i++) {
        sh[i] = (size_t)shape[i];
    }
    if (dims == 1) {
        (void)rm_nufft_scratch_len(n_modes, REPLAY_EPS, &len, NULL);
    } else if (dims == 2) {
        (void)rm_nufft_grid_scratch_len_2d(sh, REPLAY_EPS, &len, NULL);
    } else {
        (void)rm_nufft_grid_scratch_len_3d(sh, REPLAY_EPS, &len, NULL);
    }
    return len;
}

/* Run a polar row: value (2 numbers) and variance (3 numbers) are five numbers in a row. */
static XLOPER12 *replay_call_polar(HMODULE xll, const cursor *c, bool *skipped)
{
    static XLOPER12 cells[5];
    static XLOPER12 value;
    static XLOPER12 variance;
    double v[5];
    fn_uncertainty fn = (fn_uncertainty)(void (*)(void))GetProcAddress(xll, "xll_polar");
    *skipped = true;
    if (c->n - c->pos != 5U || fn == NULL) {
        return NULL;
    }
    for (size_t i = 0; i < 5U; i++) {
        v[i] = bits_to_double(c->tok[c->pos + i]);
    }
    make_block(&value, &cells[0], v, 1, 2);
    make_block(&variance, &cells[2], &v[2], 1, 3);
    *skipped = false;
    return fn(&value, &variance);
}

/* Run a fast-transform row of 1D or grid shape. */
static XLOPER12 *replay_call_fast(HMODULE xll, const replay_map *m, cursor *c, size_t n_res, bool *skipped)
{
    XLOPER12 p;
    XLOPER12 s;
    XLOPER12 sh;
    double *points = NULL;
    double *values = NULL;
    double *shape = NULL;
    size_t n_points = 0;
    size_t n_values = 0;
    size_t n_shape = 0;
    long sign = 0;
    long n_modes = 0;
    XLOPER12 *r = NULL;
    bool ok = cur_int(c, &sign);
    *skipped = true;
    if (ok && m->dims == 1) {
        ok = cur_int(c, &n_modes);
        n_shape = 1U;
    } else if (ok) {
        ok = cur_shape(c, &shape, &n_shape) && n_shape == (size_t)m->dims;
    }
    ok = ok && cur_slice(c, &points, &n_points) && cur_slice(c, &values, &n_values);
    if (ok && n_points > 0U && n_values > 0U && (m->dims == 1 || n_shape > 0U)) {
        void (*proc)(void) = (void (*)(void))GetProcAddress(xll, m->procedure);
        size_t n_out = n_res / 2U;
        double eps = REPLAY_EPS;
        const size_t scratch = replay_scratch(m->dims, shape, (size_t)n_modes);
        *skipped = false;
        (void)make_operand(&p, points, n_points);
        (void)make_operand(&s, values, n_values);
        if (m->dims == 1) {
            r = ((fn_line)proc)(&p, &s, (double)sign, eps, (double)n_out, (double)scratch);
        } else {
            (void)make_operand(&sh, shape, n_shape);
            r = ((fn_grid)proc)(&p, &s, &sh, (double)sign, eps, (double)n_out, (double)scratch);
            free_operand(&sh);
        }
        free_operand(&p);
        free_operand(&s);
    }
    free(points);
    free(values);
    free(shape);
    return r;
}

/* Replay one R line. Returns without a count when the line is not an R line. */
static void replay_line(HMODULE xll, char *line, char **tok, replay_counts *rc)
{
    char *f[8];
    size_t nf = 0;
    char *p = line;
    cursor c;
    cursor res;
    const char *name;
    const replay_map *m = NULL;
    bool skipped = true;
    const XLOPER12 *r = NULL;
    while (nf < 8U) {
        f[nf++] = p;
        p = strchr(p, '\t');
        if (p == NULL) {
            break;
        }
        *p++ = '\0';
    }
    if (nf < 7U || strcmp(f[0], "R") != 0) {
        return;
    }
    rc->lines++;
    name = f[3];
    for (size_t i = 0; i < sizeof g_replay_map / sizeof g_replay_map[0]; i++) {
        size_t len = strlen(g_replay_map[i].fixture);
        if (strncmp(name, g_replay_map[i].fixture, len) == 0 && name[len] == ':') {
            m = &g_replay_map[i];
        }
    }
    if (m == NULL || !is_registered(m->procedure) || strcmp(f[1], "f64") != 0) {
        rc->not_registered++;
        return;
    }
    c.tok = tok;
    c.pos = 0;
    c.n = split_commas(f[4], tok, REPLAY_TOKENS / 2U);
    res.tok = &tok[REPLAY_TOKENS / 2U];
    res.n = strcmp(f[5], "-") == 0 ? 0U : split_commas(f[5], res.tok, REPLAY_TOKENS / 2U);
    r = m->dims == 0 ? replay_call_polar(xll, &c, &skipped) : replay_call_fast(xll, m, &c, res.n, &skipped);
    if (skipped) {
        rc->empty_slice++;
        return;
    }
    rc->replayed++;
    if (!replay_matches(r, strtol(f[6], NULL, 10), res.tok, res.n)) {
        note_difference(rc, name);
    }
}

/* Read the results file and replay it. A missing file fails. */
static void run_replay(HMODULE xll, const char *path)
{
    replay_counts rc = {0, 0, 0, 0, 0, 0};
    FILE *file = fopen(path, "r");
    static char line[REPLAY_LINE_MAX];
    bool end_seen = false;
    check(file != NULL, "replay: the results file can be read");
    if (file != NULL) {
        static char *tok[REPLAY_TOKENS];
        while (fgets(line, (int)REPLAY_LINE_MAX, file) != NULL) {
            const size_t len = strcspn(line, "\r\n");
            if (len < REPLAY_LINE_MAX) {
                line[len] = '\0';
            }
            end_seen = end_seen || strncmp(line, "END", 3U) == 0;
            replay_line(xll, line, tok, &rc);
        }
        check(end_seen, "replay: the results file ends with an END line");
        check(rc.replayed > 0U, "replay: at least one row was replayed");
        check(rc.differences == 0U, "replay: every replayed row gives the same bits or the mapped error");
    }
    (void)printf("replay: %llu R lines, %llu replayed, %llu of functions not registered, %llu with an empty slice, %llu "
                 "differences\n",
                 (unsigned long long)rc.lines, (unsigned long long)rc.replayed,
                 (unsigned long long)rc.not_registered, (unsigned long long)rc.empty_slice,
                 (unsigned long long)rc.differences);
    if (file != NULL) {
        (void)fclose(file);
    }
}
