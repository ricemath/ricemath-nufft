"""Makes cobol/copy/*.cpy and cobol/tests/COVERAGE.cob from capi/include/ricemath_nufft.h.
Run from the repository root: python3 -I cobol/tools/gen_cobol.py
"""
import re

hdr = open("capi/include/ricemath_nufft.h", encoding="utf-8").read()
funcs = re.findall(r"int32_t (rm_nufft_\w+)\(\s*(.*?)\);", hdr, re.S)
defines = re.findall(r"#define (RM_NUFFT_\w+) (\d+)", hdr)

GEN = "*> Made from capi/include/ricemath_nufft.h by cobol/tools/gen_cobol.py. Do not edit.\n"


def cobname(c):
    return c.replace("_", "-")


def write(path, text):
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)


def consts():
    o = [GEN, "*> Status codes, signs and mode orders of the header.\n"]
    for k, v in defines:
        o.append(f"78 {cobname(k)} VALUE {v}.\n")
    return "".join(o)


TYPES = GEN + """*> The error detail of every function (rm_nufft_error). Pass it BY REFERENCE; the last argument.
*> Use COPY RMNUFFT-TYPES REPLACING ==:P:== BY ==MY==. to get names with your own prefix.
01 :P:-ERROR.
   05 :P:-ERROR-KIND     USAGE BINARY-LONG.
   05 :P:-ERROR-NAME     PIC X(32).
   05 :P:-ERROR-REASON   PIC X(64).
   05 :P:-ERROR-EXPECTED USAGE BINARY-DOUBLE UNSIGNED.
   05 :P:-ERROR-FOUND    USAGE BINARY-DOUBLE UNSIGNED.
*> One complex number, one complex number with its variance, one polar value. A table of complex
*> numbers is a table of COMP-2 (COMP-1 for _f32) with the real part first: re, im, re, im, ...
*> A table of variances has three items for each number: re, im, covariance.
01 :P:-COMPLEX.
   05 :P:-RE COMP-2.
   05 :P:-IM COMP-2.
01 :P:-COMPLEX-VARIANCE.
   05 :P:-VRE COMP-2.
   05 :P:-VIM COMP-2.
   05 :P:-COVARIANCE COMP-2.
01 :P:-POLAR-VALUE.
   05 :P:-AMPLITUDE COMP-2.
   05 :P:-AMPLITUDE-STD-DEV COMP-2.
   05 :P:-PHASE COMP-2.
   05 :P:-PHASE-STD-DEV COMP-2.
01 :P:-COMPLEX-F32.
   05 :P:-RE-F32 COMP-1.
   05 :P:-IM-F32 COMP-1.
01 :P:-COMPLEX-VARIANCE-F32.
   05 :P:-VRE-F32 COMP-1.
   05 :P:-VIM-F32 COMP-1.
   05 :P:-COVARIANCE-F32 COMP-1.
01 :P:-POLAR-VALUE-F32.
   05 :P:-AMPLITUDE-F32 COMP-1.
   05 :P:-AMPLITUDE-STD-DEV-F32 COMP-1.
   05 :P:-PHASE-F32 COMP-1.
   05 :P:-PHASE-STD-DEV-F32 COMP-1.
"""


def parse(args):
    res = []
    for a in (x.strip() for x in args.split(",")):
        m = re.match(r"(const )?(\w+?)\s*(\*?)\s*(\w+)$", a)
        _, ty, ptr, nm = m.groups()
        res.append((ty, bool(ptr), nm))
    return res


def kind_of(f):
    base = re.sub(r"_f32$", "", f)[len("rm_nufft_"):]
    dim = 2 if "_2d" in base else 3 if "_3d" in base else 1
    if base.startswith("polar"):
        return "polar", dim
    if "batch" in base:
        return ("batch1" if base.startswith("nufft1") else "batch2"), dim
    if "grid_scratch_len" in base:
        return "gscratch", dim
    if base.startswith("nufft3_scratch_len"):
        return "t3scratch", dim
    if base.startswith("scratch_len"):
        return "scratch", dim
    if base.startswith("nufft3"):
        return "t3", dim
    if base.startswith(("nudft1", "nufft1")):
        return "t1", dim
    return "t2", dim


def item(nm, f32, kind, dim, bad):
    """COBOL operand for one C argument."""
    s = "-F" if f32 else "-D"
    pr = 2 ** dim
    n_out = {"t1": 4 if dim == 1 else pr, "t2": 4, "t3": 3, "batch1": 8, "batch2": 8}.get(kind, 4)
    n_in = {"batch1": 8, "batch2": 8}.get(kind, 4) if kind != "t2" or dim == 1 else pr
    if kind == "t2":
        n_in = 4 if dim == 1 else pr
    table = {
        "points": "BY REFERENCE P" + s, "targets": "BY REFERENCE T" + s,
        "strengths": "BY REFERENCE S" + s, "modes": "BY REFERENCE S" + s,
        "std_strengths": "BY REFERENCE Z" + s, "std_points": "BY REFERENCE Z" + s,
        "shape": "BY REFERENCE SHP", "out": "BY REFERENCE OUT" + s,
        "variance": "BY REFERENCE VAR" + s, "scratch": "BY REFERENCE SCR",
        "order_buf": "BY REFERENCE ORD", "out_len": "BY REFERENCE OUTLEN",
        "error": "BY REFERENCE ERR",
        "n_points": "BY VALUE NP", "n_targets": "BY VALUE NT",
        "n_strengths": f"BY VALUE NIN{n_in}", "n_modes": f"BY VALUE NIN{n_in}",
        "n_std_strengths": "BY VALUE N1", "n_std_points": "BY VALUE N1",
        "n_out": f"BY VALUE NOUT{n_out}", "n_variance": "BY VALUE NOUT4" if kind.startswith("batch") else f"BY VALUE NOUT{n_out}",
        "n_scratch": "BY VALUE NSCR", "n_order": "BY VALUE NORD", "count": "BY VALUE CNT",
        "sign_flag": "BY VALUE SIGN-BAD" if bad else "BY VALUE SIGN-OK",
        "eps": "BY VALUE EPS" + ("-BAD" if bad else "") + s, "mode_order": "BY VALUE MODE-ORDER",
        "n": "BY VALUE NP",
    }
    r = table[nm]
    if nm in ("points", "targets", "strengths", "modes", "std_strengths", "std_points", "shape",
              "out", "variance", "order_buf"):
        r += "(1)"
    return r


def coverage():
    o = [GEN]
    o.append("""IDENTIFICATION DIVISION.
PROGRAM-ID. COVERAGE.
*> Calls each function of the header that COBOL can call, once with good input and once with
*> input that the C library rejects. The status of the bad call must not be 0, the error detail
*> must name an argument, and the program must go on. Where a result has a sibling (the _u form
*> with zero uncertainty, the _f32 form), the two results must agree.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMNUFFT-CONST.
COPY RMNUFFT-TYPES REPLACING ==:P:== BY ==RM==.
01 ERR.
   05 ERR-KIND USAGE BINARY-LONG.
   05 ERR-NAME PIC X(32).
   05 ERR-REASON PIC X(64).
   05 ERR-EXPECTED USAGE BINARY-DOUBLE UNSIGNED.
   05 ERR-FOUND USAGE BINARY-DOUBLE UNSIGNED.
01 ST USAGE BINARY-LONG.
01 N-FAIL PIC 9(6) VALUE 0.
01 N-CHECK PIC 9(6) VALUE 0.
01 K PIC 9(6).
01 NP USAGE BINARY-DOUBLE UNSIGNED VALUE 4.
01 NT USAGE BINARY-DOUBLE UNSIGNED VALUE 3.
01 N1 USAGE BINARY-DOUBLE UNSIGNED VALUE 1.
01 NIN2 USAGE BINARY-DOUBLE UNSIGNED VALUE 2.
01 NIN4 USAGE BINARY-DOUBLE UNSIGNED VALUE 4.
01 NIN8 USAGE BINARY-DOUBLE UNSIGNED VALUE 8.
01 NOUT2 USAGE BINARY-DOUBLE UNSIGNED VALUE 2.
01 NOUT3 USAGE BINARY-DOUBLE UNSIGNED VALUE 3.
01 NOUT4 USAGE BINARY-DOUBLE UNSIGNED VALUE 4.
01 NOUT8 USAGE BINARY-DOUBLE UNSIGNED VALUE 8.
01 NSCR USAGE BINARY-DOUBLE UNSIGNED VALUE 4000000.
01 NORD USAGE BINARY-DOUBLE UNSIGNED VALUE 8.
01 CNT USAGE BINARY-DOUBLE UNSIGNED VALUE 2.
01 OUTLEN USAGE BINARY-DOUBLE UNSIGNED VALUE 0.
01 SIGN-OK USAGE BINARY-LONG VALUE 1.
01 SIGN-BAD USAGE BINARY-LONG VALUE 7.
01 MODE-ORDER USAGE BINARY-LONG VALUE 0.
01 EPS-D COMP-2 VALUE 1.0E-10.
01 EPS-BAD-D COMP-2 VALUE -1.0.
*> A float BY VALUE: cobc passes a COMP-1 as a double. A double whose low 32 bits are the float
*> gives the C function the right float (little-endian CPU, float and double in one register).
01 EPS-FB.
   05 EPS-FL COMP-1 VALUE 1.0E-5.
   05 FILLER USAGE BINARY-LONG VALUE 0.
01 EPS-F REDEFINES EPS-FB COMP-2.
01 EPS-BAD-FB.
   05 EPS-BAD-FL COMP-1 VALUE -1.0.
   05 FILLER USAGE BINARY-LONG VALUE 0.
01 EPS-BAD-F REDEFINES EPS-BAD-FB COMP-2.
01 SHP USAGE BINARY-DOUBLE UNSIGNED OCCURS 3 TIMES.
01 ORD USAGE BINARY-DOUBLE UNSIGNED OCCURS 64 TIMES.
01 P-D COMP-2 OCCURS 64 TIMES.
01 T-D COMP-2 OCCURS 64 TIMES.
01 S-D COMP-2 OCCURS 64 TIMES.
01 Z-D COMP-2 OCCURS 64 TIMES VALUE 0.
01 OUT-D COMP-2 OCCURS 256 TIMES.
01 VAR-D COMP-2 OCCURS 768 TIMES.
01 P-F COMP-1 OCCURS 64 TIMES.
01 T-F COMP-1 OCCURS 64 TIMES.
01 S-F COMP-1 OCCURS 64 TIMES.
01 Z-F COMP-1 OCCURS 64 TIMES VALUE 0.
01 OUT-F COMP-1 OCCURS 256 TIMES.
01 VAR-F COMP-1 OCCURS 768 TIMES.
01 SCR PIC X(64000000).
01 SAVED.
   05 SV-ROW OCCURS 120 TIMES.
      10 SV COMP-2 OCCURS 16 TIMES.
01 DIFF COMP-2.
01 LIM COMP-2.
01 NAME-TXT PIC X(40).
PROCEDURE DIVISION.
MAIN-PARA.
    PERFORM VARYING K FROM 1 BY 1 UNTIL K > 64
        COMPUTE P-D(K) = 0.2 * K - 1.3
        COMPUTE T-D(K) = 0.15 * K
        COMPUTE S-D(K) = 0.5 + 0.25 * K - 0.0625 * K * K / 4
        MOVE P-D(K) TO P-F(K)
        MOVE T-D(K) TO T-F(K)
        MOVE S-D(K) TO S-F(K)
    END-PERFORM
    MOVE 2 TO SHP(1) SHP(2) SHP(3)
""")
    idx = 0
    saved = {}
    for f, args in funcs:
        a = parse(args)
        kind, dim = kind_of(f)
        if kind == "polar":
            continue
        idx += 1
        f32 = f.endswith("_f32")
        s = "-F" if f32 else "-D"
        base = f[: -4] if f32 else f
        saved[f] = idx
        o.append(f"    *> {f}\n")
        o.append(f"    MOVE \"{f}\" TO NAME-TXT\n")
        for bad in (True, False):
            o.append(f"    INITIALIZE OUT{s} VAR{s} ERR\n" if False else "")
            o.append(f"    PERFORM VARYING K FROM 1 BY 1 UNTIL K > 256 MOVE 0 TO OUT{s}(K) END-PERFORM\n")
            o.append(f"    CALL \"{f}\" USING\n")
            for ty, ptr, nm in a:
                o.append("        " + item(nm, f32, kind, dim, bad) + "\n")
            o.append("        RETURNING ST\n")
            o.append("    ADD 1 TO N-CHECK\n")
            if bad:
                o.append("    IF ST = 0 OR ERR-NAME = SPACES OR ERR-NAME(1:1) = LOW-VALUE\n"
                         "        ADD 1 TO N-FAIL DISPLAY \"FAIL: bad input not rejected: \" NAME-TXT\n"
                         "    END-IF\n")
            else:
                o.append("    IF ST NOT = 0\n"
                         "        ADD 1 TO N-FAIL DISPLAY \"FAIL: \" NAME-TXT \" status \" ST \" \" ERR-NAME \" \" ERR-REASON\n"
                         "    END-IF\n")
        if kind in ("scratch", "gscratch", "t3scratch"):
            continue
        # Save the plain double results; compare a sibling with the saved one.
        sib = None
        if "_u" in base and not f32:
            sib = base.replace("_u", "", 1)
            sib = sib if sib in saved else None
            if sib is None:
                sib = re.sub(r"_u(?=_|$)", "", base)
        if f32:
            sib = base
        if not f32 and "_u" not in base:
            o.append(f"    PERFORM VARYING K FROM 1 BY 1 UNTIL K > 16 MOVE OUT-D(K) TO SV({idx}, K) END-PERFORM\n")
        else:
            ref = saved.get(sib)
            if ref is None and sib is not None:
                ref = saved.get(re.sub(r"_u(?=_|$)", "", sib))
            if ref is None:
                raise SystemExit("no sibling for " + f)
            tol = "0" if not f32 else "0.001"
            o.append(f"    PERFORM VARYING K FROM 1 BY 1 UNTIL K > 16\n"
                     f"        ADD 1 TO N-CHECK\n"
                     f"        COMPUTE DIFF = FUNCTION ABS(OUT{s}(K) - SV({ref}, K))\n"
                     f"        COMPUTE LIM = {tol} * (1 + FUNCTION ABS(SV({ref}, K)))\n"
                     f"        IF DIFF > LIM\n"
                     f"            ADD 1 TO N-FAIL DISPLAY \"FAIL: result differs from {sib}: \" NAME-TXT\n"
                     f"            MOVE 17 TO K\n"
                     f"        END-IF\n"
                     f"    END-PERFORM\n")
            if not f32:
                o.append(f"    PERFORM VARYING K FROM 1 BY 1 UNTIL K > 16 MOVE OUT-D(K) TO SV({idx}, K) END-PERFORM\n")
    o.append("""    DISPLAY "checks: " N-CHECK ", failures: " N-FAIL
    IF N-FAIL > 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.
""")
    return "".join(o)


write("cobol/copy/RMNUFFT-CONST.cpy", consts())
write("cobol/copy/RMNUFFT-TYPES.cpy", TYPES)
write("cobol/tests/COVERAGE.cob", coverage())
