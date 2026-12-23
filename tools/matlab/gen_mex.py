"""Write the MEX gateway table and the MATLAB wrappers from the C header.

Usage: gen_mex.py [--check | --list | --list-skipped]
Standard library only. Run it from anywhere.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_nufft.h"
OUT = ROOT / "matlab" / "generated"
TABLE = OUT / "ricemath_nufft_mex_table.h"
PKG = OUT / "+ricemath" / "+nufft"
SKIP_ARGS = {"order_buf", "n_order", "count", "mode_order"}
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"
DIM_RE = re.compile(r"_([123])d(?=_|$)")
HIDDEN = {"out", "out_len", "variance", "scratch", "error", "n_out", "n_scratch", "n_variance"}
KINDS = (
    "nudft1_direct",
    "nudft2_direct",
    "nufft3_scratch_len",
    "grid_scratch_len",
    "scratch_len",
    "nufft1",
    "nufft2",
    "nufft3",
    "polar",
)

DOCS = {
    "points": "points: real array, n rows of D columns, in radians",
    "targets": "targets: real array, n rows of D columns",
    "strengths": "strengths: complex vector, one value for each point",
    "modes": "modes: complex vector of mode values",
    "std_strengths": "std_strengths: complex vector, one item or one for each sample",
    "std_points": "std_points: real array, one row or one row for each point, in radians",
    "shape": "shape: vector of D positive integers (grid size)",
    "sign_flag": "sign_flag: 0 for the minus sign, 1 for the plus sign",
    "eps": "eps: relative accuracy, real scalar",
    "n": "n: number of modes, real scalar",
    "n_modes": "n_modes: number of output modes, real scalar",
    "value": "value: complex array",
    "variance": "variance: struct with the real fields re, im and covariance",
}


def parse_header(text):
    """Return the exported functions as (c name, [(type, name)])."""
    funcs = []
    for m in re.finditer(r"^int32_t (rm_nufft_\w+)\(([^)]*)\);", text, re.M):
        args = []
        for part in m.group(2).split(","):
            ctype, name = " ".join(part.split()).rsplit(" ", 1)
            stars = len(name) - len(name.lstrip("*"))
            args.append((ctype + " *" * stars, name.lstrip("*")))
        funcs.append((m.group(1), args))
    return funcs


def split_name(cname):
    """Return the Rust-side name and the f32 flag of a C export."""
    base = cname[len("rm_nufft_") :]
    if base.endswith("_f32"):
        return base[:-4], True
    return base, False


def kind_of(base):
    if "batch" in base:
        return "batch"
    for key in KINDS:
        if base.startswith(key):
            return key
    return "unknown"


def dim_of(base):
    m = DIM_RE.search(base)
    return int(m.group(1)) if m else 1


def classify(funcs):
    """Split the exports into bound and skipped lists."""
    bound, skipped = [], []
    for cname, args in funcs:
        base, f32 = split_name(cname)
        names = {a[1] for a in args}
        item = (cname, base, f32, args)
        if names & SKIP_ARGS or kind_of(base) in ("batch", "unknown"):
            skipped.append(item)
        else:
            bound.append(item)
    return bound, skipped


def n_out_expr(kind, d):
    if kind in ("nudft1_direct", "nufft1"):
        return "rm_prod(shape, %d)" % d if d > 1 else "n_modes"
    return "n_targets" if kind == "nufft3" else "n_points"


def scratch_call(kind, d, ftag):
    if kind == "nufft3":
        return (
            "rm_nufft_nufft3_scratch_len_%dd%s(points, n_points, targets, n_targets, eps, "
            "&n_scratch, &error)" % (d, ftag)
        )
    if d > 1:
        return "rm_nufft_grid_scratch_len_%dd%s(shape, eps, &n_scratch, &error)" % (d, ftag)
    return "rm_nufft_scratch_len%s(%s, eps, &n_scratch, &error)" % (
        ftag,
        "n_out" if kind == "nufft1" else "n_modes",
    )


def input_lines(args, d, flag, ctype, cx):
    """Return the declarations that read the MATLAB inputs, and the next index."""
    lines, idx = [], 1
    for _ctyp, name in args:
        if name in HIDDEN or name.startswith("n_"):
            continue
        p = "prhs[%d]" % idx
        if name in ("points", "targets", "std_points"):
            lines.append("    size_t n_%s = 0;" % name)
            lines.append(
                '    const %s *%s = rm_real_in(%s, %d, %s, &n_%s, "%s");'
                % (ctype, name, p, d, flag, name, name)
            )
        elif name in ("strengths", "modes", "std_strengths"):
            lines.append("    size_t n_%s = 0;" % name)
            lines.append(
                '    const %s *%s = rm_complex_in(%s, %s, &n_%s, "%s");'
                % (cx, name, p, flag, name, name)
            )
        elif name == "shape":
            lines.append('    const size_t *shape = rm_shape_in(%s, %d, "shape");' % (p, d))
        elif name == "sign_flag":
            lines.append('    const int32_t sign_flag = rm_flag_in(%s, "sign_flag");' % p)
        elif name == "eps":
            lines.append('    const %s eps = (%s)rm_scalar_in(%s, "eps");' % (ctype, ctype, p))
        elif name == "n":
            lines.append('    const size_t n = rm_count_in(%s, "n");' % p)
        idx += 1
    return lines, idx


def glue(cname, base, f32, args):
    """Return the lines of the C glue function of one export."""
    kind, d = kind_of(base), dim_of(base)
    ftag = "_f32" if f32 else ""
    flag = "1" if f32 else "0"
    ctype = "float" if f32 else "double"
    cx = "rm_nufft_complex" + ftag
    names = [a[1] for a in args]
    lines, idx = input_lines(args, d, flag, ctype, cx)
    if kind in ("nudft1_direct", "nufft1") and d == 1:
        lines.append('    const size_t n_modes = rm_count_in(prhs[%d], "n_modes");' % idx)
        idx += 1
    head = ["    rm_expect_args(nrhs, %d);" % (idx - 1)]
    head += ["    rm_nufft_error error;", "    (void)memset(&error, 0, sizeof error);"]
    lines = head + lines
    call = []
    for name in names:
        if name in ("n_out", "n_variance", "n_scratch"):
            continue
        if name == "out_len":
            call.append("&out_len")
        elif name == "error":
            call.append("&error")
        elif name in ("out", "variance", "scratch"):
            call.extend([name, "n_scratch" if name == "scratch" else "n_out"])
        elif name == "n_modes" and kind == "nufft2":
            call.append("n_modes")
        else:
            call.append(name)
    if kind.endswith("scratch_len"):
        lines.append("    size_t out_len = 0;")
        lines.append("    rm_check(%s(%s), &error);" % (cname, ", ".join(call)))
        lines.append("    plhs[0] = mxCreateDoubleScalar((double)out_len);")
        return lines
    lines.append("    const size_t n_out = %s;" % n_out_expr(kind, d))
    if "scratch" in names:
        lines.append("    size_t n_scratch = 0;")
        lines.append("    rm_check(%s, &error);" % scratch_call(kind, d, ftag))
        lines.append("    %s *scratch = rm_alloc(n_scratch, sizeof(%s));" % (cx, cx))
    lines.append("    %s *out = rm_alloc(n_out, sizeof(%s));" % (cx, cx))
    if "variance" in names:
        cv = "rm_nufft_complex_variance" + ftag
        lines.append("    %s *variance = rm_alloc(n_out, sizeof(%s));" % (cv, cv))
    lines.append("    rm_check(%s(%s), &error);" % (cname, ", ".join(call)))
    lines.append("    plhs[0] = rm_complex_out(out, n_out, %s);" % flag)
    if "variance" in names:
        lines.append("    plhs[1] = rm_variance_out(variance, n_out, %s);" % flag)
    return lines


def table_text(bound, version):
    out = [
        "/* Generated by tools/matlab/gen_mex.py from capi/include/ricemath_nufft.h. Do not edit. */",
        "#ifndef RICEMATH_NUFFT_MEX_TABLE_H",
        "#define RICEMATH_NUFFT_MEX_TABLE_H",
        "",
        '#define RICEMATH_NUFFT_MEX_VERSION "%s"' % version,
        "",
    ]
    entries, rust_names = [], []
    for cname, base, f32, args in bound:
        short = cname[len("rm_nufft_") :]
        fn = "glue_" + short
        out.append("static void %s(int nrhs, mxArray *plhs[], const mxArray *prhs[])" % fn)
        out.append("{")
        if base == "polar":
            out.append("    rm_expect_args(nrhs, 2);")
            out.append("    rm_polar_call(prhs, plhs, %d);" % (1 if f32 else 0))
        else:
            out.extend(glue(cname, base, f32, args))
        out.append("}")
        out.append("")
        entries.append((short, fn))
        if not f32:
            rust_names.append(base)
    out.append("static const rm_entry rm_table[] = {")
    for short, fn in sorted(entries):
        out.append('    {"%s", %s},' % (short, fn))
    out.append("};")
    out.append("")
    out.append("static const char *const rm_names[] = {")
    for n in sorted(rust_names):
        out.append('    "%s",' % n)
    out.append("};")
    out.append("")
    out.append("#endif")
    return "\n".join(out) + "\n", sorted(rust_names)


def wrapper_inputs(base, args):
    if base == "polar":
        return ["value", "variance"]
    names = [a[1] for a in args]
    ins = [n for n in names if n not in HIDDEN and not n.startswith("n_")]
    if kind_of(base) in ("nudft1_direct", "nufft1") and dim_of(base) == 1:
        ins.append("n_modes")
    return ins


def fold(head, items, tail, indent):
    """Join the items after head; break the line with MATLAB continuation when it is long."""
    lines, cur = [], head
    for k, item in enumerate(items):
        piece = item + (", " if k < len(items) - 1 else tail)
        if len(cur) + len(piece) > 92:
            lines.append(cur.rstrip() + " ...")
            cur = indent
        cur += piece
    lines.append(cur)
    return lines


def comment_fold(text):
    """Break a usage comment line at 90 characters."""
    out, cur = [], "%"
    for word in text.split():
        if len(cur) + len(word) > 90:
            out.append(cur)
            cur = "%       "
        cur += " " + word if cur.strip("% ") else "   " + word
    out.append(cur)
    return out


def wrapper(base, args):
    kind = kind_of(base)
    names = [a[1] for a in args]
    ins = wrapper_inputs(base, args)
    outs = "out"
    if kind.endswith("scratch_len"):
        outs = "len"
    elif "variance" in names:
        outs = "[out, variance]"
    lines = fold("function varargout = %s(" % base, ins, ")", "        ")
    lines.append("%%%s Call %s of the C library." % (base.upper(), base))
    lines.append("%")
    lines.extend(comment_fold("%s = ricemath.nufft.%s(%s)" % (outs, base, ", ".join(ins))))
    lines.append("%")
    lines.append("%   Inputs:")
    lines.extend("%%     %s" % DOCS.get(name, name) for name in ins)
    lines.append("%   A single input calls the f32 export and gives single output.")
    lines.append("%   Outputs:")
    if base == "polar":
        lines.append("%     out: struct with amplitude, amplitude_std_dev, phase, phase_std_dev")
    elif kind.endswith("scratch_len"):
        lines.append("%     len: scratch length in complex items")
    else:
        lines.append("%     out: complex column vector (grid results in C order)")
        if "variance" in names:
            lines.append("%     variance: struct with re, im and covariance columns")
    lines.append("%   Errors:")
    lines.append("%     ricemath:nufft:<kind> with the C error text (kind: invalid_input,")
    lines.append("%     length, overflow, null_pointer, internal).")
    lines.append("%")
    lines.append("%%   %s" % COPYRIGHT)
    lines.append("")
    lines.append(
        "    [varargout{1:max(nargout, 1)}] = ricemath_nufft_call('%s'%s);"
        % (base, "".join(", " + n for n in ins))
    )
    lines.append("end")
    return "\n".join(lines) + "\n"


def command_wrapper(name, summary):
    return (
        "function varargout = %s()\n%%%s %s\n%%\n%%   Errors: none.\n%%\n%%   %s\n\n"
        "    [varargout{1:max(nargout, 1)}] = ricemath_nufft_call('%s');\nend\n"
        % (name, name.upper(), summary, COPYRIGHT, name)
    )


def build():
    funcs = parse_header(HEADER.read_text(encoding="utf-8"))
    bound, skipped = classify(funcs)
    cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    version = re.search(r'^version = "([^"]+)"', cargo, re.M).group(1)
    table, names = table_text(bound, version)
    files = {TABLE: table}
    for _cname, base, f32, args in bound:
        if not f32:
            files[PKG / (base + ".m")] = wrapper(base, args)
    files[PKG / "version.m"] = command_wrapper("version", "Version of the library.")
    files[PKG / "functions.m"] = command_wrapper("functions", "Names of the bound functions.")
    files[OUT / "miss_hit.cfg"] = "enable: false\n"
    return files, names, skipped


def main(argv):
    files, names, skipped = build()
    mode = argv[1] if len(argv) > 1 else ""
    if mode == "--list":
        print("\n".join(names))
    elif mode == "--list-skipped":
        print("\n".join(sorted({split_name(s[0])[0] for s in skipped})))
    elif mode == "--check":
        bad = [p for p, t in files.items() if not p.exists() or p.read_text(encoding="utf-8") != t]
        present = {p for p in OUT.rglob("*") if p.is_file()}
        bad.extend(sorted(present - set(files)))
        for path in bad:
            print("stale or unknown generated file: %s" % path.relative_to(ROOT))
        return 1 if bad else 0
    else:
        for path, text in files.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
