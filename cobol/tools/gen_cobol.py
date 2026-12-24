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


FIX_OPS = {
    "points": ("PTS-D(1)", "PTS-F(1)", True), "n_points": ("NPN", "NPN", False),
    "strengths": ("VAL-D(1)", "VAL-F(1)", True), "modes": ("VAL-D(1)", "VAL-F(1)", True),
    "n_strengths": ("NVN", "NVN", False), "n_modes": ("NVN", "NVN", False),
    "std_strengths": ("SDV-D(1)", "", True), "n_std_strengths": ("NSDN", "", False),
    "std_points": ("SPT-D(1)", "", True), "n_std_points": ("NSPN", "", False),
    "targets": ("TGT-D(1)", "TGT-F(1)", True), "n_targets": ("NTN", "NTN", False),
    "shape": ("SHP(1)", "SHP(1)", True), "sign_flag": ("SIGNV", "SIGNV", False),
    "eps": ("EPS-D", "EPS-F", False), "out": ("OUT-D(1)", "OUT-F(1)", True),
    "n_out": ("NOUTN", "NOUTN", False), "variance": ("VAR-D(1)", "", True),
    "n_variance": ("NOUTN", "", False), "scratch": ("SCR(1:1)", "SCR(1:1)", True),
    "n_scratch": ("NSCR", "NSCR", False), "out_len": ("NSCR", "NSCR", True), "error": ("ERR", "ERR", True),
}


def fix_call(fname, f32, ret="ST"):
    a = parse(dict(funcs)[fname])
    o = [f"    CALL \"{fname}\" USING\n"]
    for _, ptr, nm in a:
        d, f, byref = FIX_OPS[nm]
        o.append(f"        {'BY REFERENCE' if byref else 'BY VALUE'} {f if f32 else d}\n")
    o.append(f"        RETURNING {ret}\n")
    return "".join(o)


def fixtures():
    o = [GEN, """IDENTIFICATION DIVISION.
PROGRAM-ID. FIXTURES.
*> Replays the rows of tests/fixtures/values.tsv (flattened by cobol/tools/flatten_fixtures.py) through
*> the C library: type 1, 2 and 3 in 1, 2 and 3 axes, in double and float, the direct sum, and the
*> variance of the form with uncertainties. The polar rows need a struct BY VALUE: COBOL cannot do that.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT FLAT ASSIGN TO DYNAMIC FLAT-PATH ORGANIZATION IS LINE SEQUENTIAL FILE STATUS IS FLAT-ST.
DATA DIVISION.
FILE SECTION.
FD FLAT.
01 FLAT-REC PIC X(300).
WORKING-STORAGE SECTION.
COPY RMNUFFT-CONST.
01 FLAT-PATH PIC X(512).
01 FLAT-ST PIC XX.
01 ERR.
   05 ERR-KIND USAGE BINARY-LONG.
   05 ERR-NAME PIC X(32).
   05 ERR-REASON PIC X(64).
   05 ERR-EXPECTED USAGE BINARY-DOUBLE UNSIGNED.
   05 ERR-FOUND USAGE BINARY-DOUBLE UNSIGNED.
01 ST USAGE BINARY-LONG.
01 N-FAIL PIC 9(6) VALUE 0.
01 N-CHECK PIC 9(6) VALUE 0.
01 N-ROWS PIC 9(6) VALUE 0.
01 K PIC 9(6).
01 TOK PIC X(40) OCCURS 13 TIMES.
01 CODE-IN PIC 9.
01 DIM-IN PIC 9.
01 SIGN-IN PIC S9.
01 SIGNV USAGE BINARY-LONG.
01 S1 PIC 9(6).
01 S2 PIC 9(6).
01 S3 PIC 9(6).
01 C-PTS PIC 9(6).
01 C-TGT PIC 9(6).
01 C-VAL PIC 9(6).
01 C-SD PIC 9(6).
01 C-SPT PIC 9(6).
01 C-WANT PIC 9(6).
01 SCALE-IN COMP-2.
01 NPN USAGE BINARY-DOUBLE UNSIGNED.
01 NVN USAGE BINARY-DOUBLE UNSIGNED.
01 NTN USAGE BINARY-DOUBLE UNSIGNED.
01 NSDN USAGE BINARY-DOUBLE UNSIGNED.
01 NSPN USAGE BINARY-DOUBLE UNSIGNED.
01 NOUTN USAGE BINARY-DOUBLE UNSIGNED.
01 NSCR USAGE BINARY-DOUBLE UNSIGNED VALUE 4000000.
01 SHP USAGE BINARY-DOUBLE UNSIGNED OCCURS 3 TIMES.
01 EPS-D COMP-2 VALUE 1.0E-12.
*> A float BY VALUE: cobc passes a COMP-1 as a double. A double whose low 32 bits are the float
*> gives the C function the right float (little-endian CPU, float and double in one register).
01 EPS-FB.
   05 EPS-FL COMP-1 VALUE 1.0E-5.
   05 FILLER USAGE BINARY-LONG VALUE 0.
01 EPS-F REDEFINES EPS-FB COMP-2.
01 PTS-D COMP-2 OCCURS 128 TIMES.
01 TGT-D COMP-2 OCCURS 128 TIMES.
01 VAL-D COMP-2 OCCURS 512 TIMES.
01 SDV-D COMP-2 OCCURS 128 TIMES.
01 SPT-D COMP-2 OCCURS 128 TIMES.
01 WANT-D COMP-2 OCCURS 1024 TIMES.
01 OUT-D COMP-2 OCCURS 1024 TIMES.
01 VAR-D COMP-2 OCCURS 1536 TIMES.
01 PTS-F COMP-1 OCCURS 128 TIMES.
01 TGT-F COMP-1 OCCURS 128 TIMES.
01 VAL-F COMP-1 OCCURS 512 TIMES.
01 OUT-F COMP-1 OCCURS 1024 TIMES.
01 SCR PIC X(64000000).
01 DIFF COMP-2.
01 LIM COMP-2.
01 TOL COMP-2.
01 CMP-N PIC 9(6).
01 CMP-NAME PIC X(40).
PROCEDURE DIVISION.
MAIN-PARA.
    ACCEPT FLAT-PATH FROM ENVIRONMENT "RM_NUFFT_FLAT"
    OPEN INPUT FLAT
    IF FLAT-ST NOT = "00"
        DISPLAY "cannot open the fixture file: " FLAT-PATH
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    PERFORM UNTIL 1 = 2
        READ FLAT AT END EXIT PERFORM END-READ
        PERFORM ONE-ROW
    END-PERFORM
    CLOSE FLAT
    ADD 1 TO N-CHECK
    IF N-ROWS NOT = 116
        ADD 1 TO N-FAIL
        DISPLAY "FAIL: fixture row count " N-ROWS
    END-IF
    DISPLAY "rows: " N-ROWS ", checks: " N-CHECK ", failures: " N-FAIL
    IF N-FAIL > 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

READ-NUM.
    READ FLAT AT END DISPLAY "short fixture file" MOVE 1 TO RETURN-CODE STOP RUN END-READ.

ONE-ROW.
    ADD 1 TO N-ROWS
    UNSTRING FLAT-REC DELIMITED BY SPACE INTO TOK(1) TOK(2) TOK(3) TOK(4) TOK(5) TOK(6) TOK(7)
        TOK(8) TOK(9) TOK(10) TOK(11) TOK(12) TOK(13)
    COMPUTE CODE-IN = FUNCTION NUMVAL(TOK(1))
    COMPUTE DIM-IN = FUNCTION NUMVAL(TOK(2))
    COMPUTE SIGN-IN = FUNCTION NUMVAL(TOK(3))
    COMPUTE S1 = FUNCTION NUMVAL(TOK(4))
    COMPUTE S2 = FUNCTION NUMVAL(TOK(5))
    COMPUTE S3 = FUNCTION NUMVAL(TOK(6))
    COMPUTE C-PTS = FUNCTION NUMVAL(TOK(7))
    COMPUTE C-TGT = FUNCTION NUMVAL(TOK(8))
    COMPUTE C-VAL = FUNCTION NUMVAL(TOK(9))
    COMPUTE C-SD = FUNCTION NUMVAL(TOK(10))
    COMPUTE C-SPT = FUNCTION NUMVAL(TOK(11))
    COMPUTE C-WANT = FUNCTION NUMVAL(TOK(12))
    COMPUTE SCALE-IN = FUNCTION NUMVAL-F(TOK(13))
    IF SIGN-IN = 1 MOVE RM-NUFFT-SIGN-PLUS TO SIGNV ELSE MOVE RM-NUFFT-SIGN-MINUS TO SIGNV END-IF
    PERFORM VARYING K FROM 1 BY 1 UNTIL K > C-PTS
        PERFORM READ-NUM
        COMPUTE PTS-D(K) = FUNCTION NUMVAL-F(FLAT-REC)
        MOVE PTS-D(K) TO PTS-F(K)
    END-PERFORM
    PERFORM VARYING K FROM 1 BY 1 UNTIL K > C-TGT
        PERFORM READ-NUM
        COMPUTE TGT-D(K) = FUNCTION NUMVAL-F(FLAT-REC)
        MOVE TGT-D(K) TO TGT-F(K)
    END-PERFORM
    PERFORM VARYING K FROM 1 BY 1 UNTIL K > C-VAL
        PERFORM READ-NUM
        COMPUTE VAL-D(K) = FUNCTION NUMVAL-F(FLAT-REC)
        MOVE VAL-D(K) TO VAL-F(K)
    END-PERFORM
    PERFORM VARYING K FROM 1 BY 1 UNTIL K > C-SD
        PERFORM READ-NUM
        COMPUTE SDV-D(K) = FUNCTION NUMVAL-F(FLAT-REC)
    END-PERFORM
    PERFORM VARYING K FROM 1 BY 1 UNTIL K > C-SPT
        PERFORM READ-NUM
        COMPUTE SPT-D(K) = FUNCTION NUMVAL-F(FLAT-REC)
    END-PERFORM
    PERFORM VARYING K FROM 1 BY 1 UNTIL K > C-WANT
        PERFORM READ-NUM
        COMPUTE WANT-D(K) = FUNCTION NUMVAL-F(FLAT-REC)
    END-PERFORM
    COMPUTE NPN = C-PTS / DIM-IN
    COMPUTE NVN = C-VAL / 2
    COMPUTE NTN = C-TGT / DIM-IN
    COMPUTE NSDN = C-SD / 2
    MOVE C-SPT TO NSPN
    MOVE S1 TO SHP(1)
    MOVE S2 TO SHP(2)
    MOVE S3 TO SHP(3)
    EVALUATE CODE-IN ALSO DIM-IN
""", ]
    cases = [
        (1, 1, "nufft1", "line", "nudft1_direct", "NOUTN = S1"),
        (2, 1, "nufft2", "line", "nudft2_direct", "NOUTN = NPN"),
        (1, 2, "nufft1_2d", "grid", None, "NOUTN = S1 * S2"),
        (2, 2, "nufft2_2d", "grid", None, "NOUTN = NPN"),
        (1, 3, "nufft1_3d", "grid", None, "NOUTN = S1 * S2 * S3"),
        (2, 3, "nufft2_3d", "grid", None, "NOUTN = NPN"),
        (3, 1, "nufft3_1d", "t3", None, "NOUTN = NTN"),
        (3, 2, "nufft3_2d", "t3", None, "NOUTN = NTN"),
        (3, 3, "nufft3_3d", "t3", None, "NOUTN = NTN"),
    ]
    for code, dim, nm, _, direct, nout in cases:
        o.append(f"        WHEN {code} ALSO {dim}\n")
        o.append(f"            COMPUTE {nout}\n")
        o.append(f"            MOVE \"{nm} double\" TO CMP-NAME\n")
        o.append("            PERFORM CLEAR-OUT\n")
        if code == 3:
            o.append(fix_call(f"rm_nufft_nufft3_scratch_len_{dim}d", False).replace("\n    ", "\n            ").replace("    CALL", "            CALL", 1))
        o.append(fix_call("rm_nufft_" + nm, False).replace("\n    ", "\n            ").replace("    CALL", "            CALL", 1))
        o.append("            COMPUTE TOL = 1.0E-11 * SCALE-IN\n            PERFORM CMP-D\n")
        if direct:
            o.append(f"            MOVE \"{direct}\" TO CMP-NAME\n            PERFORM CLEAR-OUT\n")
            o.append(fix_call("rm_nufft_" + direct, False).replace("\n    ", "\n            ").replace("    CALL", "            CALL", 1))
            o.append("            COMPUTE TOL = 1.0E-9 * SCALE-IN\n            PERFORM CMP-D\n")
        o.append(f"            MOVE \"{nm} float\" TO CMP-NAME\n            PERFORM CLEAR-OUT\n")
        if code == 3:
            o.append(fix_call(f"rm_nufft_nufft3_scratch_len_{dim}d_f32", True).replace("\n    ", "\n            ").replace("    CALL", "            CALL", 1))
        o.append(fix_call("rm_nufft_" + nm + "_f32", True).replace("\n    ", "\n            ").replace("    CALL", "            CALL", 1))
        o.append("            COMPUTE TOL = 1.0E-4 * SCALE-IN\n            PERFORM CMP-F\n")
    o.append("        WHEN 4 ALSO 1\n            MOVE S1 TO NOUTN\n            MOVE \"nufft1_u double\" TO CMP-NAME\n            PERFORM CLEAR-OUT\n")
    o.append(fix_call("rm_nufft_nufft1_u", False).replace("\n    ", "\n            ").replace("    CALL", "            CALL", 1))
    o.append("""            COMPUTE TOL = 1.0E-11 * SCALE-IN
            PERFORM VARYING K FROM 1 BY 1 UNTIL K > 3 * NOUTN
                MOVE VAR-D(K) TO OUT-D(K)
            END-PERFORM
            COMPUTE C-WANT = C-WANT
            PERFORM CMP-D
    END-EVALUATE.

CLEAR-OUT.
    PERFORM VARYING K FROM 1 BY 1 UNTIL K > 1024
        MOVE 0 TO OUT-D(K)
        MOVE 0 TO OUT-F(K)
    END-PERFORM
    PERFORM VARYING K FROM 1 BY 1 UNTIL K > 1536
        MOVE 0 TO VAR-D(K)
    END-PERFORM.

*> The status must be 0 and each item of the result must be near the wanted item.
CMP-D.
    ADD 1 TO N-CHECK
    IF ST NOT = 0
        ADD 1 TO N-FAIL
        DISPLAY "FAIL: " CMP-NAME " status " ST " " ERR-NAME " " ERR-REASON
    ELSE
        PERFORM VARYING K FROM 1 BY 1 UNTIL K > C-WANT
            COMPUTE DIFF = FUNCTION ABS(OUT-D(K) - WANT-D(K))
            IF DIFF > TOL
                ADD 1 TO N-FAIL
                DISPLAY "FAIL: " CMP-NAME " item " K " differs by " DIFF
                MOVE C-WANT TO K
            END-IF
        END-PERFORM
    END-IF.

CMP-F.
    ADD 1 TO N-CHECK
    IF ST NOT = 0
        ADD 1 TO N-FAIL
        DISPLAY "FAIL: " CMP-NAME " status " ST " " ERR-NAME " " ERR-REASON
    ELSE
        PERFORM VARYING K FROM 1 BY 1 UNTIL K > C-WANT
            COMPUTE DIFF = FUNCTION ABS(OUT-F(K) - WANT-D(K))
            IF DIFF > TOL
                ADD 1 TO N-FAIL
                DISPLAY "FAIL: " CMP-NAME " item " K " differs by " DIFF
                MOVE C-WANT TO K
            END-IF
        END-PERFORM
    END-IF.
""")
    return "".join(o)


write("cobol/tests/FIXTURES.cob", fixtures())
