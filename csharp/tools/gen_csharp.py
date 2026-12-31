"""Writes csharp/src/Native.cs and csharp/src/Transform.cs from the C header.

Use --check to compare the files on disk with the output (no write).
"""
import importlib.util
import pathlib
import re
import sys
from itertools import starmap

ROOT = pathlib.Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi/include/ricemath_nufft.h"
OUT = ROOT / "csharp/src"

_spec = importlib.util.spec_from_file_location("gen_java", pathlib.Path(__file__).resolve().parents[2] / "java/tools/gen_java.py")
assert _spec is not None and _spec.loader is not None
_gen_java = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_gen_java)
camel = _gen_java.camel

PD = {
    "points": "point rows, in radians", "strengths": "complex strengths, one pair per point",
    "modes": "complex modes, one pair per mode", "targets": "target frequency rows",
    "stdStrengths": "standard deviations of the complex values, as pairs",
    "stdPoints": "standard deviations of the point coordinates", "nModes": "number of modes",
    "n": "number of modes", "shape": "number of modes on each axis", "sign": "sign of the exponent",
    "eps": "tolerance", "count": "number of vectors", "modeOrder": "order of the modes",
}


def pascal(name):
    return "".join(p[:1].upper() + p[1:] if not re.fullmatch(r"\dd", p) else p.upper() for p in name.split("_"))


def up(s):
    return s[0].upper() + s[1:]


def parse():
    text = HEADER.read_text(encoding="utf-8")
    funcs = []
    for m in re.finditer(r"int32_t (rm_nufft_\w+)\(([^)]*)\);", text):
        # The forms of this language come with its own task.
        if m.group(1) in ("rm_nufft_scratch_len_ratio", "rm_nufft_scratch_len_i64"):
            continue
        params = []
        for p in m.group(2).split(","):
            mm = re.match(r"(.*?)(\w+)$", " ".join(p.split()))
            assert mm is not None
            params.append((mm.group(1).strip().replace(" *", "*").replace("* ", "*"), mm.group(2)))
        funcs.append((m.group(1), params))
    return funcs


def ntype(ctype):
    base = ctype.replace("const ", "")
    table = {"int32_t": "int", "size_t": "nuint", "double": "double", "float": "float",
             "size_t*": "nuint*", "rm_nufft_error*": "NativeError*", "double*": "double*", "float*": "float*"}
    if base in table:
        return table[base]
    if base.endswith("*"):
        return "float*" if "f32" in base else "double*"
    raise ValueError(ctype)


def native(funcs):
    out = ["// Written by csharp/tools/gen_csharp.py from the C header. Do not edit.",
           "using System.Runtime.InteropServices;", "", "namespace RiceMath.Nufft;", "",
           "internal static unsafe partial class Native", "{"]
    first = True
    for name, params in funcs:
        if name in ("rm_nufft_polar", "rm_nufft_polar_f32"):
            continue
        if not first:
            out.append("")
        first = False
        args = ", ".join(f"{ntype(t)} {"@out" if n == "out" else camel(n)}" for t, n in params)
        out += ['    [LibraryImport("ricemath_nufft_capi")]', "    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]",
                f"    internal static partial int {name}({args});"]
    return "\n".join([*out, "}", ""])


def scratch_method(name, core, scr, T):
    d = scr.group(1) or scr.group(2)
    if core == "scratch_len":
        return ("ScratchLen", f"long n, {T} eps", "Native.NonNegative(n, \"n\")", "(nuint)n, eps",
                "Number of complex scratch cells that a transform with n modes needs.", "")
    if scr.group(2):
        return (pascal("grid_scratch_len_" + d + "d"), f"ReadOnlySpan<long> shape, {T} eps", "",
                "pShape, eps", "Number of complex scratch cells for a grid transform of this shape.",
                f"        nuint[] shapeArray = Native.Shape(shape, {d}, \"shape\");\n")
    return (pascal("nufft3_scratch_len_" + d + "d"),
            f"ReadOnlySpan<{T}> points, ReadOnlySpan<{T}> targets, {T} eps", "",
            "sPoints, (nuint)nPoints, sTargets, (nuint)nTargets, eps",
            "Number of complex scratch cells for a type 3 transform.",
            (f"        long nPoints = Native.Rows(points, {d}, \"points\");\n"
             f"        long nTargets = Native.Rows(targets, {d}, \"targets\");\n"))


def scratch(name, core, scr, T):
    mn, sig, _, args, doc, pre = scratch_method(name, core, scr, T)
    docs = "".join(f"    /// <param name=\"{x.split()[-1]}\">{PD.get(x.split()[-1], 'number of modes')}</param>\n"
                   for x in sig.split(", "))
    if scr.group(2):
        fixed = "fixed (nuint* pShape = shapeArray)"
    elif core == "scratch_len":
        fixed = ""
    else:
        fixed = f"fixed ({T}* sPoints = points, sTargets = targets)"
    chk = "        Native.NonNegative(n, \"n\");\n" if core == "scratch_len" else ""
    call = f"Native.Check(Native.{name}({args}, &result, &err), &err);"
    if fixed:
        body = f"        {fixed}\n        {{\n            {call}\n        }}\n"
    else:
        body = f"        {call}\n"
    return f"""
    /// <summary>{doc} Calls {name}.</summary>
{docs}    /// <returns>The number of complex cells.</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static long {mn}({sig})
    {{
{chk}{pre}        nuint result = 0;
        NativeError err = default;
{body}        return checked((long)result);
    }}
"""


def _sig(params, T, need_modes):
    sig = []
    simple = {"shape": "ReadOnlySpan<long> shape", "sign_flag": "Sign sign", "mode_order": "ModeOrder modeOrder",
              "count": "long count", "eps": f"{T} eps"}
    for ctype, pn in params:
        if pn in ("error", "out", "variance", "scratch", "order_buf") or pn.startswith("n_"):
            continue
        if pn in ("sign_flag", "count") and need_modes and "long nModes" not in sig:
            sig.append("long nModes")
        if pn in simple:
            sig.append(simple[pn])
        elif "*" in ctype:
            sig.append(f"ReadOnlySpan<{T}> {camel(pn)}")
        else:
            raise ValueError(pn)
    return sig


def _input_pre(ins, dim):
    pre = []
    for t, n in ins:
        loc = "n" + up(camel(n))
        if t.startswith("const rm_nufft_complex"):
            pre.append(f'        long {loc} = Native.Pairs({camel(n)}, "{n}");')
        else:
            pre.append(f'        long {loc} = Native.Rows({camel(n)}, {dim}, "{n}");')
    return pre


def _sizes(typ, grid, t3, isbatch, pre):
    if t3:
        return "nTargets", "nTargets", None
    if typ == 1:
        if grid:
            return "cells", "cells", "cells"
        return ("checked(nModes * count)" if isbatch else "nModes"), "nModes", "nModes"
    if grid:
        return "nPoints", "nPoints", "cells"
    if isbatch:
        pre.append('        Native.RequireDivisible(nModes, count, "modes");')
        pre.append("        long modesPerVector = nModes / count;")
        return "checked(nPoints * count)", "nPoints", "modesPerVector"
    return "nPoints", "nPoints", "nModes"


def _scratch_pre(grid, t3, dim, u, m):
    if grid:
        sl = f"GridScratchLen{dim}D(shape, eps)"
    elif t3:
        sl = f"Nufft3ScratchLen{dim}D(points, targets, eps)"
    else:
        sl = f"ScratchLen({f'checked(2 * {m} + 1)' if u else m}, eps)"
    return [f"        long nScratch = {sl};"]


def _call_args(params, ins, names, sizes):
    outn, varn = sizes
    fixed_map = {n: "s" + up(camel(n)) for _, n in ins}
    fixed_fixed = {"error": "&err", "sign_flag": "(int)sign", "mode_order": "(int)modeOrder",
                   "count": "(nuint)count", "eps": "eps", "shape": "pShape", "out": "pResult",
                   "variance": "pVariances", "scratch": "pScratch", "order_buf": "pOrder",
                   "n_scratch": "(nuint)nScratch", "n_order": "(nuint)nPoints",
                   "n_out": f"(nuint)({outn})", "n_variance": f"(nuint)({varn})"}
    args = []
    for _, pn in params:
        if pn in fixed_map:
            args.append(fixed_map[pn])
        elif pn in fixed_fixed:
            args.append(fixed_fixed[pn])
        elif pn.startswith("n_"):
            args.append("(nuint)n" + up(camel(pn[2:])))
        else:
            raise ValueError(pn)
    return args


def _fixed_lines(T, ins, names, u, grid, call):
    decls = [f"{'s' + up(camel(n))} = {camel(n)}" for _, n in ins]
    decls.append("pResult = result")
    if u:
        decls.append("pVariances = variances")
    if "scratch" in names:
        decls.append("pScratch = scratch")
    ind = "        "
    lines = [f"{ind}fixed ({T}* {', '.join(decls)})"]
    if grid:
        lines.append(f"{ind}fixed (nuint* pShape = shapeArray)")
    if "order_buf" in names:
        lines.append(f"{ind}fixed (nuint* pOrder = orderBuf)")
    return lines + [f"{ind}{{", f"{ind}    {call}", f"{ind}}}"]


def gen_method(name, params):
    short = name[len("rm_nufft_"):]
    f32 = short.endswith("_f32")
    base = short[:-4] if f32 else short
    u = base.endswith("_u")
    core = base[:-2] if u else base
    T = "float" if f32 else "double"
    if core == "polar":
        return ""
    scr = re.match(r"(?:nufft3_scratch_len_(\d)d|grid_scratch_len_(\d)d|scratch_len)$", core)
    if scr:
        return scratch(name, core, scr, T)
    dm = re.match(r"(nudft|nufft)(\d)(?:_direct)?(?:_(\d)d|(_batch))?$", core)
    if dm is None:
        raise ValueError(core)
    kind, typ_s, dim_s, batch = dm.groups()
    typ, dim, isbatch = int(typ_s), int(dim_s or 1), bool(batch)
    names = [n for _, n in params]
    grid = "shape" in names
    t3 = kind == "nufft" and typ == 3
    sig = _sig(params, T, typ == 1 and not grid and not t3)
    ins = [(t, n) for t, n in params if t.startswith("const ") and not n.startswith("n_") and n != "shape"]
    pre = _input_pre(ins, dim)
    if typ == 1 and not grid and not t3:
        pre.append('        Native.NonNegative(nModes, "nModes");')
    if grid:
        pre.append(f'        nuint[] shapeArray = Native.Shape(shape, {dim}, "shape");')
        pre.append("        long cells = Native.Product(shape);")
    if isbatch:
        pre.append('        Native.RequirePositive(count, "count");')
    outn, varn, m = _sizes(typ, grid, t3, isbatch, pre)
    pre.append(f"        {T}[] result = new {T}[checked(2 * {outn})];")
    if u:
        pre.append(f"        {T}[] variances = new {T}[checked(3 * {varn})];")
    if "scratch" in names:
        pre += _scratch_pre(grid, t3, dim, u, m)
        pre.append(f"        {T}[] scratch = new {T}[checked(2 * nScratch)];")
    if "order_buf" in names:
        pre.append("        nuint[] orderBuf = new nuint[nPoints];")
    pre.append("        NativeError err = default;")
    args = _call_args(params, ins, names, (outn, varn))
    call = f"Native.Check(Native.{name}({', '.join(args)}), &err);"
    lines = _fixed_lines(T, ins, names, u, grid, call)
    ret = ("WithVarianceF32" if f32 else "WithVariance") if u else f"{T}[]"
    ret_expr = f"new {ret}(result, variances)" if u else "result"
    pdoc = "".join(f"    /// <param name=\"{x.split()[-1]}\">{PD[x.split()[-1]]}</param>\n" for x in sig)
    mname = pascal(core + ("_u" if u else ""))
    return f"""
    /// <summary>
    /// Calls {name}. Arrays hold complex numbers as pairs (real part, imaginary part) and variances as
    /// triples (variance of the real part, variance of the imaginary part, covariance). Points are rows of {dim} value(s).
    /// </summary>
{pdoc}    /// <returns>{"The result and its variances." if u else "The result."}</returns>
    /// <exception cref="NufftException">The C library rejects an input.</exception>
    public static {ret} {mname}({", ".join(sig)})
    {{
{chr(10).join(pre)}
{chr(10).join(lines)}
        return {ret_expr};
    }}
"""


def transform(funcs):
    head = """// Written by csharp/tools/gen_csharp.py from the C header. Do not edit.
namespace RiceMath.Nufft;

/// <summary>
/// Non-uniform fast Fourier transforms. Each method calls one function of the C library.
/// Each call uses its own buffers, so the methods are safe to call from many threads.
/// </summary>
public static unsafe partial class Transform
{"""
    body = "".join(starmap(gen_method, funcs))
    return head + body.rstrip("\n") + "\n}\n"


def main():
    funcs = parse()
    files = {"Native.cs": native(funcs), "Transform.cs": transform(funcs)}
    check = "--check" in sys.argv
    stale = [OUT / fn for fn, text in files.items()
             if check and (not (OUT / fn).exists() or (OUT / fn).read_text(encoding="utf-8") != text)]
    for path in stale:
        print(f"{path} differs from the generator output")
    if not check:
        for fn, text in files.items():
            (OUT / fn).write_text(text, encoding="utf-8")
    sys.exit(1 if stale else 0)


main()
