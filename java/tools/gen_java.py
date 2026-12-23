#!/usr/bin/env python3
"""Writes java/src/main/java/com/ricemath/nufft/Nufft.java and Descriptors.java from the C header.

Use --check to compare the files on disk with the output (no write).
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi/include/ricemath_nufft.h"
OUT = ROOT / "java/src/main/java/com/ricemath/nufft"


PD = {
    "points": "point rows, in radians",
    "strengths": "complex strengths, one pair per point",
    "n": "number of modes",
    "modes": "complex modes, one pair per mode",
    "stdStrengths": "standard deviations of the complex values, as pairs",
    "stdPoints": "standard deviations of the point coordinates",
    "targets": "target frequency rows",
    "nModes": "number of modes",
    "shape": "number of modes on each axis",
    "sign": "sign of the exponent",
    "eps": "tolerance",
    "count": "number of vectors",
    "modeOrder": "order of the modes",
}


def camel(name):
    parts = name.split("_")
    return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])


def parse():
    text = HEADER.read_text(encoding="utf-8")
    funcs = []
    for m in re.finditer(r"int32_t (rm_nufft_\w+)\(([^)]*)\);", text):
        params = []
        for p in m.group(2).split(","):
            p = " ".join(p.split())
            mm = _need(re.match(r"(.*?)(\w+)$", p))
            ctype = mm.group(1).strip()
            ctype = ctype.replace(" *", "*").replace("* ", "*")
            params.append((ctype, mm.group(2)))
        funcs.append((m.group(1), params))
    return funcs


def layout(ctype):
    if ctype == "int32_t":
        return "INT"
    if ctype == "size_t":
        return "LONG"
    if ctype == "double":
        return "DOUBLE"
    if ctype == "float":
        return "FLOAT"
    if ctype.endswith("*"):
        return "ADDR"
    if ctype == "rm_nufft_complex":
        return "CPLX"
    if ctype == "rm_nufft_complex_f32":
        return "CPLX32"
    if ctype == "rm_nufft_complex_variance":
        return "CVAR"
    if ctype == "rm_nufft_complex_variance_f32":
        return "CVAR32"
    raise ValueError(ctype)


def descriptors(funcs):
    lines = [
        "package com.ricemath.nufft;",
        "",
        "import java.lang.foreign.FunctionDescriptor;",
        "import java.util.LinkedHashMap;",
        "import java.util.Map;",
        "",
        "/** Function descriptors of the C library. Written by java/tools/gen_java.py. */",
        "final class Descriptors {",
        "    /** The descriptor of each C function, by C name. */",
        "    static final Map<String, FunctionDescriptor> ALL = build();",
        "",
        "    private Descriptors() {",
        "    }",
        "",
        "    private static Map<String, FunctionDescriptor> build() {",
        "        Map<String, FunctionDescriptor> m = new LinkedHashMap<>();",
    ]
    for name, params in funcs:
        args = ", ".join("Layouts." + layout(t) for t, _ in params)
        lines.append(f'        m.put("{name}", FunctionDescriptor.of(Layouts.INT, {args}));')
    lines += ["        return m;", "    }", "}", ""]
    return "\n".join(lines)


def _need(match):
    if match is None:
        raise ValueError("unexpected header text")
    return match


def _polar(name, f32, T, L, es):
    rec = "PolarValueF32" if f32 else "PolarValue"
    return f"""
    /**
     * Converts a complex value and its variance to amplitude and phase. Calls {name}.
     *
     * @param re real part of the value
     * @param im imaginary part of the value
     * @param varRe variance of the real part
     * @param varIm variance of the imaginary part
     * @param covariance covariance of the real and imaginary parts
     * @return amplitude and phase with their standard deviations
     */
    public static {rec} polar({T} re, {T} im, {T} varRe, {T} varIm, {T} covariance) {{
        try (Arena a = Arena.ofConfined()) {{
            MemorySegment out = a.allocate({4 * es}, 8);
            MemorySegment err = Native.errorSegment(a);
            MemorySegment v = a.allocate({2 * es}, 8);
            v.set(ValueLayout.JAVA_{L}, 0, re);
            v.set(ValueLayout.JAVA_{L}, {es}, im);
            MemorySegment c = a.allocate({3 * es}, 8);
            c.set(ValueLayout.JAVA_{L}, 0, varRe);
            c.set(ValueLayout.JAVA_{L}, {es}, varIm);
            c.set(ValueLayout.JAVA_{L}, {2 * es}, covariance);
            Native.check(Native.call("{name}", v, c, out, err), err);
            return new {rec}(out.get(ValueLayout.JAVA_{L}, 0), out.get(ValueLayout.JAVA_{L}, {es}),
                out.get(ValueLayout.JAVA_{L}, {2 * es}), out.get(ValueLayout.JAVA_{L}, {3 * es}));
        }}
    }}
"""


def _scratch_parts(core, scr, T, L):
    d = scr.group(1) or scr.group(2)
    if core == "scratch_len":
        return ("scratchLen", f"long n, {T} eps", "n, eps, out, err", "",
                "Number of complex scratch cells that a transform with n modes needs.")
    if scr.group(2):
        pre = f"""            Native.requireLength(shape, {d}, "shape");
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
"""
        return (camel("grid_scratch_len_" + d + "d"), f"long[] shape, {T} eps",
                "sShape, eps, out, err", pre,
                "Number of complex scratch cells for a grid transform of this shape.")
    pre = f"""            long nPoints = Native.rows(points, {d}, "points");
            long nTargets = Native.rows(targets, {d}, "targets");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_{L}, points);
            MemorySegment sTargets = a.allocateFrom(ValueLayout.JAVA_{L}, targets);
"""
    return (camel("nufft3_scratch_len_" + d + "d"), f"{T}[] points, {T}[] targets, {T} eps",
            "sPoints, nPoints, sTargets, nTargets, eps, out, err", pre,
            "Number of complex scratch cells for a type 3 transform.")


def _scratch(name, core, scr, T, L):
    jn, sig, call_args, pre, body_doc = _scratch_parts(core, scr, T, L)
    docs = "".join(
        f"     * @param {x.split()[-1]} {PD.get(x.split()[-1], 'number of modes')}\n"
        for x in sig.split(", "))
    return f"""
    /**
     * {body_doc} Calls {name}.
     *
{docs}     * @return the number of complex cells
     */
    public static long {jn}({sig}) {{
        try (Arena a = Arena.ofConfined()) {{
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.errorSegment(a);
{pre}            Native.check(Native.call("{name}", {call_args}), err);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }}
    }}
"""


JAVA_PARAM = {
    "shape": "long[] shape",
    "sign_flag": "Sign sign",
    "mode_order": "ModeOrder modeOrder",
    "count": "long count",
}


def _signature(params, T, need_modes):
    sig = []
    inserted = False
    for ctype, pn in params:
        if pn in ("error", "out", "variance", "scratch", "order_buf") or pn.startswith("n_"):
            continue
        if pn in ("sign_flag", "count") and need_modes and not inserted:
            sig.append("long nModes")
            inserted = True
        if pn in JAVA_PARAM:
            sig.append(JAVA_PARAM[pn])
        elif pn == "eps":
            sig.append(f"{T} eps")
        elif "*" in ctype:
            sig.append(f"{T}[] {camel(pn)}")
        else:
            raise ValueError(pn)
    return sig


def _checks(params, dim, grid, isbatch):
    pre = []
    for t, n in params:
        if n.startswith("n_") or not t.startswith("const "):
            continue
        cap = n[0].upper() + camel(n)[1:]
        if t.startswith("const rm_nufft_complex"):
            pre.append(f'            long n{cap} = Native.pairs({camel(n)}, "{n}");')
        elif t.rstrip("*") in ("const double", "const float"):
            pre.append(f'            long n{cap} = Native.rows({camel(n)}, {dim}, "{n}");')
    if grid:
        pre.append(f'            Native.requireLength(shape, {dim}, "shape");')
        pre.append("            long cells = Native.product(shape);")
    if isbatch:
        pre.append('            Native.requirePositive(count, "count");')
    return pre


def _sizes(typ, t3, grid, isbatch, pre):
    """Returns the names of the output size, the variance size and the mode count."""
    if t3:
        return "nTargets", "nTargets", None
    if typ == 1:
        if grid:
            return "cells", "cells", "cells"
        if isbatch:
            return "nModes * count", "nModes", "nModes"
        return "nModes", "nModes", "nModes"
    if grid:
        return "nPoints", "nPoints", "cells"
    if isbatch:
        pre.append('            Native.requireDivisible(nModes, count, "modes");')
        pre.append("            long mPer = nModes / count;")
        return "nPoints * count", "nPoints", "mPer"
    return "nPoints", "nPoints", "nModes"


def _scratch_seg(ctx, m):
    f32s = "_f32" if ctx["f32"] else ""
    dim = ctx["dim"]
    if ctx["grid"]:
        return f'            long nScratch = Native.scratchLen(a, "rm_nufft_grid_scratch_len_{dim}d{f32s}", sShape, eps);'
    if ctx["t3"]:
        return (f'            long nScratch = Native.scratchLen3(a, "rm_nufft_nufft3_scratch_len_{dim}d{f32s}", '
                "sPoints, nPoints, sTargets, nTargets, eps);")
    mm = ("2 * " + m + " + 1" if ctx["u"] else m) if m else ""
    return f'            long nScratch = Native.scratchLen1(a, "rm_nufft_scratch_len{f32s}", {mm}, eps);'


def _segments(ctx, params, outn, varn, m):
    L = ctx["L"]
    es = ctx["es"]
    seg = []
    for ctype, pn in params:
        if ctype.startswith("const ") and "*" in ctype and pn != "shape":
            seg.append(f"            MemorySegment s{camel(pn)[0].upper() + camel(pn)[1:]} = a.allocateFrom(ValueLayout.JAVA_{L}, {camel(pn)});")
    if ctx["grid"]:
        seg.append("            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);")
    seg.append(f"            MemorySegment out = a.allocate(Native.bytes({outn}, {2 * es}), 8);")
    if ctx["u"]:
        seg.append(f"            MemorySegment variance = a.allocate(Native.bytes({varn}, {3 * es}), 8);")
    names = [n for _, n in params]
    if "scratch" in names:
        seg.append(_scratch_seg(ctx, m))
        seg.append(f"            MemorySegment scratch = a.allocate(Native.bytes(nScratch, {2 * es}), 8);")
    if "order_buf" in names:
        seg.append("            MemorySegment orderBuf = a.allocate(Native.bytes(nPoints, 8), 8);")
    seg.append("            MemorySegment err = Native.errorSegment(a);")
    return seg


FIXED_ARG = {
    "error": "err", "sign_flag": "sign.code", "mode_order": "modeOrder.code", "count": "count",
    "eps": "eps", "shape": "sShape", "out": "out", "variance": "variance", "scratch": "scratch",
    "order_buf": "orderBuf", "n_scratch": "nScratch", "n_order": "nPoints",
}


def _call_args(params, outn, varn):
    fixed = dict(FIXED_ARG, n_out=outn, n_variance=varn)
    args = []
    for _, pn in params:
        if pn in fixed:
            args.append(fixed[pn])
        elif pn.startswith("n_"):
            args.append("n" + camel(pn[2:])[0].upper() + camel(pn[2:])[1:])
        else:
            args.append("s" + camel(pn)[0].upper() + camel(pn)[1:])
    return args


def gen_method(name, params):
    short = name[len("rm_nufft_"):]
    f32 = short.endswith("_f32")
    base = short[:-4] if f32 else short
    u = base.endswith("_u")
    core = base[:-2] if u else base
    T = "float" if f32 else "double"
    L = "FLOAT" if f32 else "DOUBLE"
    es = 4 if f32 else 8
    if core == "polar":
        return _polar(name, f32, T, L, es)
    scr = re.match(r"(?:nufft3_scratch_len_(\d)d|grid_scratch_len_(\d)d|scratch_len)$", core)
    if scr:
        return _scratch(name, core, scr, T, L)
    dm = _need(re.match(r"(nudft|nufft)(\d)(?:_direct)?(?:_(\d)d|(_batch))?$", core))
    kind, typ_s, dim_s, batch = dm.groups()
    typ = int(typ_s)
    dim = int(dim_s) if dim_s else 1
    isbatch = bool(batch)
    grid = "shape" in [n for _, n in params]
    t3 = kind == "nufft" and typ == 3
    sig = _signature(params, T, typ == 1 and not grid and not t3)
    pre = _checks(params, dim, grid, isbatch)
    outn, varn, m = _sizes(typ, t3, grid, isbatch, pre)
    ctx = {"f32": f32, "dim": dim, "grid": grid, "t3": t3, "u": u, "L": L, "es": es}
    segs = "\n".join(_segments(ctx, params, outn, varn, m))
    args = ", ".join(_call_args(params, outn, varn))
    if u:
        ret = "WithVarianceF32" if f32 else "WithVariance"
        ret_expr = f"new {ret}(out.toArray(ValueLayout.JAVA_{L}), variance.toArray(ValueLayout.JAVA_{L}))"
    else:
        ret = f"{T}[]"
        ret_expr = f"out.toArray(ValueLayout.JAVA_{L})"
    pdoc = "".join(f"     * @param {x.split()[-1]} {PD[x.split()[-1]]}\n" for x in sig)
    return f"""
    /**
     * Calls {name}.
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * {dim} value(s).
     *
{pdoc}     * @return {"the result and its variances" if u else "the result"}
     * @throws NufftException when the C library rejects an input
     */
    public static {ret} {camel(core + ("_u" if u else ""))}({", ".join(sig)}) {{
        try (Arena a = Arena.ofConfined()) {{
{chr(10).join(p for p in pre if p)}
{segs}
            Native.check(Native.call("{name}", {args}), err);
            return {ret_expr};
        }}
    }}
"""


def nufft(funcs):
    head = """package com.ricemath.nufft;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/**
 * Non-uniform fast Fourier transforms. Written by java/tools/gen_java.py from the C header.
 * Each method calls one function of the C library. Each call uses its own confined arena, so the
 * methods are safe to call from many threads.
 */
public final class Nufft {
    private Nufft() {
    }
"""
    body = "".join(gen_method(n, p) for n, p in funcs)
    return head + body + "}\n"


def main():
    funcs = parse()
    files = {"Descriptors.java": descriptors(funcs), "Nufft.java": nufft(funcs)}
    bad = False
    for fn, text in files.items():
        path = OUT / fn
        if "--check" in sys.argv:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                print(f"{path} differs from the generator output")
                bad = True
        else:
            path.write_text(text, encoding="utf-8")
    sys.exit(1 if bad else 0)


main()
