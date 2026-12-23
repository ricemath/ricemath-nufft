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
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"
DIM_RE = re.compile(r"_([123])d(?=_|$)")
HIDDEN = {
    "order_buf",
    "out",
    "out_len",
    "variance",
    "scratch",
    "error",
    "n_out",
    "n_scratch",
    "n_variance",
}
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
    "count": "count: number of vectors, real scalar (1 or more)",
    "mode_order": "mode_order: 0 for rising order, 1 for FFT order",
    "variance": "variance: struct with the real fields re, im and covariance",
}


def parse_header(text: str) -> list:
    """Return the exported functions as (c name, [(type, name)])."""
    funcs = []
    for m in re.finditer(r"^int32_t (rm_nufft_\w+)\(([^)]*)\);", text, re.MULTILINE):
        args = []
        for part in m.group(2).split(","):
            ctype, name = " ".join(part.split()).rsplit(" ", 1)
            stars = len(name) - len(name.lstrip("*"))
            args.append((ctype + " *" * stars, name.lstrip("*")))
        funcs.append((m.group(1), args))
    return funcs


def split_name(cname: str) -> tuple:
    """Return the Rust-side name and the f32 flag of a C export."""
    base = cname[len("rm_nufft_") :]
    if base.endswith("_f32"):
        return base[:-4], True
    return base, False


def kind_of(base: str) -> str:
    """Return the kind of a Rust-side name."""
    if "batch" in base:
        return "batch"
    for key in KINDS:
        if base.startswith(key):
            return key
    return "unknown"


def dim_of(base: str) -> int:
    """Return the dimension count of a name."""
    m = DIM_RE.search(base)
    return int(m.group(1)) if m else 1


def classify(funcs: list) -> tuple:
    """Split the exports into bound and skipped lists."""
    bound, skipped = [], []
    for cname, args in funcs:
        base, f32 = split_name(cname)
        names = {a[1] for a in args}
        item = (cname, base, f32, args)
        if kind_of(base) == "unknown":
            skipped.append(item)
        else:
            bound.append(item)
    return bound, skipped


def n_out_expr(kind: str, d: int) -> str:
    """Return the C expression of the output length."""
    if kind in ("nudft1_direct", "nufft1"):
        return f"rm_prod(shape, {d})" if d > 1 else "n_modes"
    return "n_targets" if kind == "nufft3" else "n_points"


def scratch_call(kind: str, d: int, ftag: str) -> str:
    """Return the C call for the scratch length."""
    if kind == "nufft3":
        return (
            f"rm_nufft_nufft3_scratch_len_{d}d{ftag}(points, n_points, targets, n_targets, eps, "
            "&n_scratch, &error)"
        )
    if d > 1:
        return f"rm_nufft_grid_scratch_len_{d}d{ftag}(shape, eps, &n_scratch, &error)"
    return "rm_nufft_scratch_len{}({}, eps, &n_scratch, &error)".format(
        ftag,
        "n_out" if kind == "nufft1" else "n_modes",
    )


def input_lines(args: list, d: int, flag: str, ctype: str, cx: str) -> tuple:
    """Return the declarations that read the MATLAB inputs, and the next index."""
    lines, idx = [], 1
    for _ctyp, name in args:
        if name in HIDDEN or name.startswith("n_"):
            continue
        p = f"prhs[{idx}]"
        if name in ("points", "targets", "std_points"):
            lines.extend(
                (
                    f"    size_t n_{name} = 0;",
                    (
                        f"    const {ctype} *{name} = rm_real_in("
                        f'{p}, {d}, {flag}, &n_{name}, "{name}");'
                    ),
                )
            )
        elif name in ("strengths", "modes", "std_strengths"):
            lines.extend(
                (
                    f"    size_t n_{name} = 0;",
                    f'    const {cx} *{name} = rm_complex_in({p}, {flag}, &n_{name}, "{name}");',
                )
            )
        elif name == "shape":
            lines.append(f'    const size_t *shape = rm_shape_in({p}, {d}, "shape");')
        elif name in ("sign_flag", "mode_order"):
            lines.append(f'    const int32_t {name} = rm_flag_in({p}, "{name}");')
        elif name == "eps":
            cast = "" if ctype == "double" else f"({ctype})"
            lines.append(f'    const {ctype} eps = {cast}rm_scalar_in({p}, "eps");')
        elif name == "count":
            lines.append(f'    const size_t count = rm_count_in({p}, "count");')
        elif name == "mode_order":
            lines.append(f'    const int32_t mode_order = rm_flag_in({p}, "mode_order");')
        elif name == "n":
            lines.append(f'    const size_t n = rm_count_in({p}, "n");')
        idx += 1
    return lines, idx


def call_args(names: list, var_len: str = "n_out") -> list:
    """Return the argument list of the C export call."""
    call = []
    for name in names:
        if name in ("n_out", "n_variance", "n_scratch"):
            continue
        if name == "order_buf":
            call.extend([name, "n_points"])
        elif name == "n_order":
            continue
        elif name == "out_len":
            call.append("&out_len")
        elif name == "error":
            call.append("&error")
        elif name in ("out", "variance", "scratch"):
            length = {"scratch": "n_scratch", "variance": var_len}.get(name, "n_out")
            call.extend([name, length])
        else:
            call.append(name)
    return call


def batch_sizes(base: str, ftag: str, *, with_var: bool) -> list:
    """Return the lines that size the output and the scratch of a batch function.

    A batch with uncertainties gives one variance result of one vector, and its scratch
    must fit 2 * n + 1 modes.
    """
    if base.startswith("nufft1"):
        each = "n_modes"
        lines = ["    const size_t n_out = rm_mul(count, n_modes);"]
    else:
        each = "n_each"
        lines = [
            "    const size_t n_each = count == 0 ? 0 : n_modes / count;",
            "    const size_t n_out = rm_mul(count, n_points);",
        ]
    need = each
    if with_var:
        lines.append(f"    const size_t n_var = {each if each == 'n_modes' else 'n_points'};")
        need = f"rm_mul({each}, 2) + 1"
    lines.append("    size_t n_scratch = 0;")
    call = f"rm_nufft_scratch_len{ftag}({need}, eps, &n_scratch, &error)"
    lines.append(f"    rm_check({call}, &error);")
    return lines


def glue(cname: str, base: str, args: list, *, f32: bool) -> list:
    """Return the lines of the C glue function of one export."""
    kind, d = kind_of(base), dim_of(base)
    ftag = "_f32" if f32 else ""
    flag = "1" if f32 else "0"
    ctype = "float" if f32 else "double"
    cx = "rm_nufft_complex" + ftag
    names = [a[1] for a in args]
    lines, idx = input_lines(args, d, flag, ctype, cx)
    if kind in ("nudft1_direct", "nufft1") and d == 1:
        lines.append(f'    const size_t n_modes = rm_count_in(prhs[{idx}], "n_modes");')
        idx += 1
    if kind == "batch" and base.startswith("nufft1"):
        lines.append(f'    const size_t n_modes = rm_count_in(prhs[{idx}], "n_modes");')
        idx += 1
    head = [f"    rm_expect_args(nrhs, {idx - 1});"]
    head += ["    rm_nufft_error error;", "    (void)memset(&error, 0, sizeof error);"]
    lines = head + lines
    nv = "n_var" if kind == "batch" else "n_out"
    call = call_args(names, nv)
    if kind.endswith("scratch_len"):
        lines.append("    size_t out_len = 0;")
        lines.append("    rm_check({}({}), &error);".format(cname, ", ".join(call)))
        lines.append("    plhs[0] = mxCreateDoubleScalar((double)out_len);")
        return lines
    if kind == "batch":
        lines.extend(batch_sizes(base, ftag, with_var="variance" in names))
    else:
        lines.append(f"    const size_t n_out = {n_out_expr(kind, d)};")
    if "scratch" in names:
        if kind != "batch":
            lines.append("    size_t n_scratch = 0;")
            lines.append(f"    rm_check({scratch_call(kind, d, ftag)}, &error);")
        lines.append(f"    {cx} *scratch = rm_alloc(n_scratch, sizeof({cx}));")
    if kind == "batch":
        lines.append("    size_t *order_buf = rm_alloc(n_points, sizeof(size_t));")
    lines.append(f"    {cx} *out = rm_alloc(n_out, sizeof({cx}));")
    if "variance" in names:
        cv = "rm_nufft_complex_variance" + ftag
        lines.append(f"    {cv} *variance = rm_alloc({nv}, sizeof({cv}));")
    lines.append("    rm_check({}({}), &error);".format(cname, ", ".join(call)))
    lines.append(f"    plhs[0] = rm_complex_out(out, n_out, {flag});")
    if "variance" in names:
        lines.append(f"    plhs[1] = rm_variance_out(variance, {nv}, {flag});")
    return lines


def table_text(bound: list, version: str) -> tuple:
    """Return the gateway table text and the sorted Rust names."""
    out = [
        (
            "/* Generated by tools/matlab/gen_mex.py from capi/include/ricemath_nufft.h."
            " Do not edit. */"
        ),
        "#ifndef RICEMATH_NUFFT_MEX_TABLE_H",
        "#define RICEMATH_NUFFT_MEX_TABLE_H",
        "",
        f'#define RICEMATH_NUFFT_MEX_VERSION "{version}"',
        "",
    ]
    entries, rust_names = [], []
    for cname, base, f32, args in bound:
        short = cname[len("rm_nufft_") :]
        fn = "glue_" + short
        out.extend(
            (f"static void {fn}(int nrhs, mxArray *plhs[], const mxArray *prhs[])", "{")
        )
        if base == "polar":
            out.extend(
                (
                    "    rm_expect_args(nrhs, 2);",
                    f"    rm_polar_call(prhs, plhs, {1 if f32 else 0});",
                )
            )
        else:
            out.extend(glue(cname, base, args, f32=f32))
        out.extend(("}", ""))
        entries.append((short, fn))
        if not f32:
            rust_names.append(base)
    out.append("static const rm_entry rm_table[] = {")
    for short, fn in sorted(entries):
        out.append(f'    {{"{short}", {fn}}},')
    out.extend(("};", "", "static const char *const rm_names[] = {"))
    out.extend(f'    "{n}",' for n in sorted(rust_names))
    out.extend(("};", "", "#endif"))
    return "\n".join(out) + "\n", sorted(rust_names)


def wrapper_inputs(base: str, args: list) -> list:
    """Return the MATLAB input names of a wrapper."""
    if base == "polar":
        return ["value", "variance"]
    names = [a[1] for a in args]
    ins = [n for n in names if n not in HIDDEN and not n.startswith("n_")]
    if kind_of(base) in ("nudft1_direct", "nufft1") and dim_of(base) == 1:
        ins.append("n_modes")
    if kind_of(base) == "batch" and base.startswith("nufft1"):
        ins.append("n_modes")
    return ins


def fold(head: str, items: list, tail: str, indent: str) -> list:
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


def comment_fold(text: str) -> list:
    """Break a usage comment line at 90 characters."""
    out, cur = [], "%"
    for word in text.split():
        if len(cur) + len(word) > 90:
            out.append(cur)
            cur = "%       "
        cur += " " + word if cur.strip("% ") else "   " + word
    out.append(cur)
    return out


def wrapper(base: str, args: list) -> str:
    """Return the text of one MATLAB wrapper."""
    kind = kind_of(base)
    names = [a[1] for a in args]
    ins = wrapper_inputs(base, args)
    outs = "out"
    if kind.endswith("scratch_len"):
        outs = "len"
    elif "variance" in names:
        outs = "[out, variance]"
    lines = fold(f"function varargout = {base}(", ins, ")", "        ")
    lines.extend((f"%{base.upper()} Call {base} of the C library.", "%"))
    lines.extend(comment_fold("{} = ricemath.nufft.{}({})".format(outs, base, ", ".join(ins))))
    lines.extend(("%", "%   Inputs:"))
    lines.extend(f"%     {DOCS.get(name, name)}" for name in ins)
    lines.extend(
        ("%   A single input calls the f32 export and gives single output.", "%   Outputs:")
    )
    if base == "polar":
        lines.append("%     out: struct with amplitude, amplitude_std_dev, phase, phase_std_dev")
    elif kind.endswith("scratch_len"):
        lines.append("%     len: scratch length in complex items")
    else:
        lines.append("%     out: complex column vector (grid results in C order)")
        if "variance" in names:
            lines.append("%     variance: struct with re, im and covariance columns")
    lines.extend(
        (
            "%   Errors:",
            "%     ricemath:nufft:<kind> with the C error text (kind: invalid_input,",
            "%     length, overflow, null_pointer, internal).",
            "%",
            f"%   {COPYRIGHT}",
            "",
        )
    )
    head = "    [varargout{1:max(nargout, 1)}] = ricemath_nufft_call("
    lines.extend(fold(head, [f"'{base}'", *ins], ");", "        "))
    lines.append("end")
    return "\n".join(lines) + "\n"


def command_wrapper(name: str, summary: str) -> str:
    """Return the text of a command wrapper."""
    return (
        f"function varargout = {name}()\n%{name.upper()} {summary}\n%\n%   Errors: none.\n%\n"
        f"%   {COPYRIGHT}\n\n"
        f"    [varargout{{1:max(nargout, 1)}}] = ricemath_nufft_call('{name}');\nend\n"
    )


def build() -> tuple:
    """Return the generated files, the bound names and the skipped list."""
    funcs = parse_header(HEADER.read_text(encoding="utf-8"))
    bound, skipped = classify(funcs)
    cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    found = re.search(r'^version = "([^"]+)"', cargo, re.MULTILINE)
    version = found.group(1) if found else ""
    table, names = table_text(bound, version)
    files = {TABLE: table}
    for _cname, base, f32, args in bound:
        if not f32:
            files[PKG / (base + ".m")] = wrapper(base, args)
    files[PKG / "version.m"] = command_wrapper("version", "Version of the library.")
    files[PKG / "functions.m"] = command_wrapper("functions", "Names of the bound functions.")
    files[OUT / "miss_hit.cfg"] = "enable: false\n"
    return files, names, skipped


def main(argv: list) -> int:
    """Run the command line."""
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
            print(f"stale or unknown generated file: {path.relative_to(ROOT)}")
        return 1 if bad else 0
    else:
        for path, text in files.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
