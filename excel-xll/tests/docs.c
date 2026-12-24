/* The check of docs/excel-xll.md.
 * This file is part of the harness: harness.c includes it after its own helpers.
 * It calls the exported functions, prints the example lines, and compares them with the text block that follows
 * the marker line of the document. It also checks that the document names every registered Excel id. */

#define DOCS_PATH "docs/excel-xll.md"
#define DOCS_MARKER "<!-- expected output of the XLL harness example -->"
#define DOCS_LINES 8U
#define DOCS_LINE_MAX 512U
#define DOCS_FILE_MAX 262144U

/* The result of a function as one line: rows end with ';', numbers with ',', 12 significant digits. */
static void docs_format(const XLOPER12 *r, char *out, size_t capacity)
{
    out[0] = '\0';
    if (r == NULL) {
        (void)snprintf(out, capacity, "null");
    } else if ((r->xltype & xltypeMask) == xltypeErr) {
        (void)snprintf(out, capacity, "%s", r->val.err == xlerrNum ? "#NUM!" : "#VALUE!");
    } else if ((r->xltype & xltypeMask) == xltypeMulti) {
        size_t used = 0;
        for (int i = 0; i < r->val.array.rows * r->val.array.columns && used + 40U < capacity; i++) {
            const int column = i % r->val.array.columns;
            const char *separator = ", ";
            int n;
            if (i == 0) {
                separator = "";
            } else if (column == 0) {
                separator = "; ";
            }
            n = snprintf(out + used, capacity - used, "%s%.12g", separator, r->val.array.lparray[i].val.num);
            used += n > 0 ? (size_t)n : 0U;
        }
    }
}

/* Fills lines[0..DOCS_LINES) with the example output. */
static size_t docs_example(HMODULE xll, char lines[][DOCS_LINE_MAX])
{
    fn_uncertainty polar = (fn_uncertainty)load_proc(xll, "xll_polar");
    fn_nudft nudft = (fn_nudft)load_proc(xll, "xll_nudft1_direct");
    fn_line line = (fn_line)load_proc(xll, "xll_nufft1");
    const double value[2] = {3.0, 4.0};
    const double variance[3] = {0.01, 0.02, 0.003};
    const double negative[3] = {-1.0, 0.02, 0.003};
    const double points[3] = {0.1, 0.5, -0.9};
    const double strengths[6] = {1.0, 0.5, -0.25, 2.0, 0.75, -1.5};
    XLOPER12 cv[2];
    XLOPER12 cvar[3];
    XLOPER12 cp[3];
    XLOPER12 cs[6];
    XLOPER12 v;
    XLOPER12 var;
    XLOPER12 p;
    XLOPER12 s;
    char body[DOCS_LINE_MAX - 64U];
    size_t scratch_len = 0;
    rm_nufft_complex *scratch;
    size_t n = 0;
    if (polar == NULL || nudft == NULL || line == NULL) {
        return 0;
    }
    make_block(&v, cv, value, 1, 2);
    make_block(&var, cvar, variance, 1, 3);
    make_block(&p, cp, points, 3, 1);
    make_block(&s, cs, strengths, 3, 2);
    docs_format(polar(&v, &var), body, sizeof body);
    (void)snprintf(lines[n++], DOCS_LINE_MAX, "NUFFT.POLAR({3,4}, {0.01,0.02,0.003}) -> %s", body);
    docs_format(nudft(&p, &s, 1.0, 2.0), body, sizeof body);
    (void)snprintf(lines[n++], DOCS_LINE_MAX, "NUFFT.NUDFT1_DIRECT(points, strengths, 1, 2) -> %s", body);
    check(rm_nufft_scratch_len(4, 1e-6, &scratch_len, NULL) == RM_NUFFT_OK, "docs: scratch length");
    scratch = calloc(scratch_len + 1U, sizeof *scratch);
    check(scratch != NULL, "docs: scratch memory");
    if (scratch != NULL) {
        docs_format(line(&p, &s, 1.0, 1e-6, 4.0, (double)scratch_len), body, sizeof body);
        (void)snprintf(lines[n++], DOCS_LINE_MAX, "NUFFT.NUFFT1(points, strengths, 1, 1E-6, 4, scratch) -> %s", body);
        free(scratch);
    }
    make_block(&var, cvar, negative, 1, 3);
    docs_format(polar(&v, &var), body, sizeof body);
    (void)snprintf(lines[n++], DOCS_LINE_MAX, "NUFFT.POLAR({3,4}, {-1,0.02,0.003}) -> %s", body);
    return n;
}

static void docs_check_names(const char *text)
{
    for (size_t i = 0; i < sizeof g_expected / sizeof g_expected[0]; i++) {
        char quoted[TEXT_MAX];
        (void)snprintf(quoted, sizeof quoted, "`%s`", g_expected[i].name);
        check(strstr(text, quoted) != NULL, "docs: the document names every registered Excel id");
        if (strstr(text, quoted) == NULL) {
            (void)printf("docs: missing %s\n", g_expected[i].name);
        }
    }
}

/* Compares the example block of the document with the lines. Prints the first differing line. */
static void docs_compare(const char *text, const char *lines, size_t count)
{
    const char *at = strstr(text, DOCS_MARKER);
    size_t i = 0;
    check(at != NULL, "docs: the marker line is in the document");
    if (at == NULL) {
        return;
    }
    at = strstr(at, "```text\n");
    check(at != NULL, "docs: a text block follows the marker");
    if (at == NULL) {
        return;
    }
    at += strlen("```text\n");
    for (; i < count; i++) {
        const size_t len = strcspn(at, "\n");
        const bool fence = strncmp(at, "```", 3U) == 0;
        if (fence || len != strlen(&lines[i * DOCS_LINE_MAX]) || strncmp(at, &lines[i * DOCS_LINE_MAX], len) != 0) {
            (void)printf("docs: line %llu differs\n  document: %.*s\n  harness:  %s\n", (unsigned long long)(i + 1U),
                         fence ? 3 : (int)len, at, &lines[i * DOCS_LINE_MAX]);
            check(false, "docs: the example block equals the harness output");
            return;
        }
        at += len + 1U;
    }
    check(strncmp(at, "```", 3U) == 0, "docs: the example block has no extra line");
}

static void check_docs(HMODULE xll)
{
    static char lines[DOCS_LINES][DOCS_LINE_MAX];
    static char text[DOCS_FILE_MAX];
    FILE *file = fopen(DOCS_PATH, "rb");
    size_t got = 0;
    size_t count;
    check(file != NULL, "docs: docs/excel-xll.md can be read");
    if (file == NULL) {
        return;
    }
    got = fread(text, 1U, sizeof text - 1U, file);
    (void)fclose(file);
    text[got] = '\0';
    count = docs_example(xll, lines);
    for (size_t i = 0; i < count; i++) {
        (void)printf("docs example: %s\n", lines[i]);
    }
    check(count == 4U, "docs: four example lines");
    docs_check_names(text);
    docs_compare(text, &lines[0][0], count);
    check(strstr(text, "TODO") == NULL, "docs: no TODO in the document");
}
