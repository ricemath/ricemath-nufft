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
            mm = re.match(r"(.*?)(\w+)$", p)
            ctype = mm.group(1).strip()
            ctype = ctype.replace(" *", "*").replace("* ", "*")
            params.append((ctype, mm.group(2)))
        funcs.append((m.group(1), params))
    return funcs


def layout(ctype):
    if ctype in ("int32_t",):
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


def gen_method(name, params):
    short = name[len("rm_nufft_"):]
    f32 = short.endswith("_f32")
    base = short[:-4] if f32 else short
    u = base.endswith("_u")
    core = base[:-2] if u else base
    T = "float" if f32 else "double"
    L = "FLOAT" if f32 else "DOUBLE"
    es = 4 if f32 else 8  # element size
    jname = camel(core + ("_u" if u else ""))
    pnames = [n for _, n in params]
    doc = f"Calls {name}."
    if core == "polar":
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
    dm = re.match(r"(nudft|nufft)(\d)(_direct)?(?:_(\d)d|(_batch))?$", core)
    scr = re.match(r"(?:nufft3_scratch_len_(\d)d|grid_scratch_len_(\d)d|scratch_len)$", core)
    if scr:
        d = scr.group(1) or scr.group(2)
        if core == "scratch_len":
            sig = f"long n, {T} eps"
            call_args = "n, eps, out, err"
            pre = ""
            jn = "scratchLen"
            body_doc = "Number of complex scratch cells that a transform with n modes needs."
        elif scr.group(2):
            sig = f"long[] shape, {T} eps"
            call_args = "sShape, eps, out, err"
            pre = f"""            Native.requireLength(shape, {d}, "shape");
            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);
"""
            jn = camel("grid_scratch_len_" + d + "d")
            body_doc = "Number of complex scratch cells for a grid transform of this shape."
        else:
            sig = f"{T}[] points, {T}[] targets, {T} eps"
            call_args = "sPoints, nPoints, sTargets, nTargets, eps, out, err"
            pre = f"""            long nPoints = Native.rows(points, {d}, "points");
            long nTargets = Native.rows(targets, {d}, "targets");
            MemorySegment sPoints = a.allocateFrom(ValueLayout.JAVA_{L}, points);
            MemorySegment sTargets = a.allocateFrom(ValueLayout.JAVA_{L}, targets);
"""
            jn = camel("nufft3_scratch_len_" + d + "d")
            body_doc = "Number of complex scratch cells for a type 3 transform."
        return f"""
    /**
     * {body_doc} Calls {name}.
     *
     * @return the number of complex cells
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
    kind, typ, direct, dim, batch = dm.groups()
    typ = int(typ)
    dim = int(dim) if dim else 1
    isbatch = bool(batch)
    grid = "shape" in pnames
    t3 = typ == 3 and kind == "nufft"
    t3 = kind == "nufft" and typ == 3
    # type 3 names look like nufft3_1d
    m3 = re.match(r"nufft3_(\d)d$", core)
    if m3:
        t3, typ, dim = True, 3, int(m3.group(1))
    # java signature
    sig = []
    need_modes = (typ == 1 and not grid and not t3)
    inserted = False
    for ctype, pn in params:
        if pn in ("error", "out", "variance", "scratch", "order_buf") or pn.startswith("n_"):
            continue
        if pn in ("sign_flag", "count") and need_modes and not inserted:
            sig.append("long nModes")
            inserted = True
        if pn == "shape":
            sig.append("long[] shape")
        elif pn == "sign_flag":
            sig.append("Sign sign")
        elif pn == "mode_order":
            sig.append("ModeOrder modeOrder")
        elif pn == "count":
            sig.append("long count")
        elif pn == "eps":
            sig.append(f"{T} eps")
        elif "*" in ctype:
            sig.append(f"{T}[] {camel(pn)}")
        else:
            raise ValueError(pn)
    pre = []
    pre.append(f'            Native.requirePositive(nModes, "modes");' if False else "")
    cplx_in = [n for t, n in params if t.startswith("const rm_nufft_complex") and not n.startswith("n_")]
    for n in cplx_in:
        pre.append(f'            long n{n[0].upper()+camel(n)[1:]} = Native.pairs({camel(n)}, "{n}");')
    real_in = [n for t, n in params if t.startswith("const ") and t.rstrip("*") in ("const double", "const float")]
    for n in real_in:
        pre.append(f'            long n{n[0].upper()+camel(n)[1:]} = Native.rows({camel(n)}, {dim}, "{n}");')
    if grid:
        pre.append(f'            Native.requireLength(shape, {dim}, "shape");')
        pre.append("            long cells = Native.product(shape);")
    if isbatch:
        pre.append('            Native.requirePositive(count, "count");')
    # modes count m and outputs
    val_name = "strengths" if "strengths" in pnames else "modes"
    if t3:
        outn, varn, m = "nTargets", "nTargets", None
    elif typ == 1:
        if grid:
            outn, varn, m = "cells", "cells", "cells"
        elif isbatch:
            outn, varn, m = "nModes * count", "nModes", "nModes"
        else:
            outn, varn, m = "nModes", "nModes", "nModes"
    elif typ == 2:
        if grid:
            outn, varn, m = "nPoints", "nPoints", "cells"
        elif isbatch:
            outn, varn, m = "nPoints * count", "nPoints", "nModes"
            pre.append("            long nModes = nModesTotal / count;")
        else:
            outn, varn, m = "nPoints", "nPoints", "nModes"
            pre.append("            long nModes = nModesTotal;")
    # fix: type 2 (non-grid) modes count variable
    if typ == 2 and not grid:
        pre = [p.replace("nModes = nModesTotal", "nModes = nModes0") for p in pre]
    out = "\n".join(p for p in pre if p)
    if typ == 2 and not grid:
        out = out.replace("long nModes0", "long nModes0")
    # segments
    seg = []
    for ctype, pn in params:
        if ctype.startswith("const ") and "*" in ctype and pn != "shape":
            seg.append(f"            MemorySegment s{camel(pn)[0].upper()+camel(pn)[1:]} = a.allocateFrom(ValueLayout.JAVA_{L}, {camel(pn)});")
    if grid:
        seg.append("            MemorySegment sShape = a.allocateFrom(ValueLayout.JAVA_LONG, shape);")
    cb = 2 * es
    seg.append(f"            MemorySegment out = a.allocate(Native.bytes({outn}, {cb}), 8);")
    if u:
        seg.append(f"            MemorySegment variance = a.allocate(Native.bytes({varn}, {3 * es}), 8);")
    # scratch
    if "scratch" in pnames:
        mm = "2 * " + m + " + 1" if u else m
        if grid:
            seg.append(f"            long nScratch = Native.scratchLen(a, \"rm_nufft_grid_scratch_len_{dim}d{'_f32' if f32 else ''}\", sShape, eps);")
        elif t3:
            seg.append(f"            long nScratch = Native.scratchLen3(a, \"rm_nufft_nufft3_scratch_len_{dim}d{'_f32' if f32 else ''}\", sPoints, nPoints, sTargets, nTargets, eps);")
        else:
            seg.append(f"            long nScratch = Native.scratchLen1(a, \"rm_nufft_scratch_len{'_f32' if f32 else ''}\", {mm}, eps);")
        seg.append(f"            MemorySegment scratch = a.allocate(Native.bytes(nScratch, {cb}), 8);")
    if "order_buf" in pnames:
        seg.append("            MemorySegment orderBuf = a.allocate(Native.bytes(nPoints, 8), 8);")
    seg.append("            MemorySegment err = Native.errorSegment(a);")
    # call args
    args = []
    for ctype, pn in params:
        c = camel(pn)
        C = c[0].upper() + c[1:]
        if pn == "error":
            args.append("err")
        elif pn == "sign_flag":
            args.append("sign.code")
        elif pn == "mode_order":
            args.append("modeOrder.code")
        elif pn == "count":
            args.append("count")
        elif pn == "eps":
            args.append("eps")
        elif pn == "shape":
            args.append("sShape")
        elif pn == "out":
            args.append("out")
        elif pn == "variance":
            args.append("variance")
        elif pn == "scratch":
            args.append("scratch")
        elif pn == "order_buf":
            args.append("orderBuf")
        elif pn == "n_out":
            args.append(outn)
        elif pn == "n_variance":
            args.append(varn)
        elif pn == "n_scratch":
            args.append("nScratch")
        elif pn == "n_order":
            args.append("nPoints")
        elif pn.startswith("n_"):
            args.append("n" + camel(pn[2:])[0].upper() + camel(pn[2:])[1:])
        else:
            args.append("s" + C)
    # type-2 modes naming: nModes count derived from modes array
    body_pre = out
    if typ == 2 and not grid:
        # modes array count
        extra = "            long nModes = " + ("nModes0 / count" if isbatch else "nModes0") + ";"
        body_pre = out.replace("            long nModes = nModesTotal / count;", "").replace("            long nModes = nModesTotal;", "")
        body_pre = body_pre.replace("long nModes0", "long nModes0")
        body_pre += "\n" + extra
    # rename pairs() count for the modes array of type 2 non-grid to nModes0
    if typ == 2 and not grid:
        body_pre = body_pre.replace("long nModes = Native.pairs(modes", "long nModes0 = Native.pairs(modes")
    if typ == 2 and not grid:
        # n_modes call argument uses nModes0 (total cells), handled below
        args = ["nModes0" if a == "nModes" else a for a in args]
    rec = ""
    if u:
        ret = ("WithVarianceF32" if f32 else "WithVariance")
        ret_expr = f"new {ret}(out.toArray(ValueLayout.JAVA_{L}), variance.toArray(ValueLayout.JAVA_{L}))"
    else:
        ret = f"{T}[]"
        ret_expr = f"out.toArray(ValueLayout.JAVA_{L})"
    if typ == 2 and not grid and isbatch:
        body_pre += '\n            Native.requireDivisible(nModes0, count, "modes");'
    sig_s = ", ".join(sig)
    segs = "\n".join(seg)
    return f"""
    /**
     * {doc}
     * Arrays hold complex numbers as pairs (real part, imaginary part) and variances as triples
     * (variance of the real part, variance of the imaginary part, covariance). Points are rows of
     * {dim} value(s).
     *
     * @return {"the result and its variances" if u else "the result"}
     * @throws NufftException when the C library rejects an input
     */
    public static {ret} {jname}({sig_s}) {{
        try (Arena a = Arena.ofConfined()) {{
{body_pre}
{segs}
            Native.check(Native.call("{name}", {", ".join(args)}), err);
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
