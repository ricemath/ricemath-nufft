*> Made from capi/include/ricemath_nufft.h by cobol/tools/gen_cobol.py. Do not edit.
IDENTIFICATION DIVISION.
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
        WHEN 1 ALSO 1
            COMPUTE NOUTN = S1
            MOVE "nufft1 double" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nufft1" USING
                BY REFERENCE PTS-D(1)
                BY VALUE NPN
                BY REFERENCE VAL-D(1)
                BY VALUE NVN
                BY VALUE SIGNV
                BY VALUE EPS-D
                BY REFERENCE OUT-D(1)
                BY VALUE NOUTN
                BY REFERENCE SCR(1:1)
                BY VALUE NSCR
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-11 * SCALE-IN
            PERFORM CMP-D
            MOVE "nudft1_direct" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nudft1_direct" USING
                BY REFERENCE PTS-D(1)
                BY VALUE NPN
                BY REFERENCE VAL-D(1)
                BY VALUE NVN
                BY VALUE SIGNV
                BY REFERENCE OUT-D(1)
                BY VALUE NOUTN
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-9 * SCALE-IN
            PERFORM CMP-D
            MOVE "nufft1 float" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nufft1_f32" USING
                BY REFERENCE PTS-F(1)
                BY VALUE NPN
                BY REFERENCE VAL-F(1)
                BY VALUE NVN
                BY VALUE SIGNV
                BY VALUE EPS-F
                BY REFERENCE OUT-F(1)
                BY VALUE NOUTN
                BY REFERENCE SCR(1:1)
                BY VALUE NSCR
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-4 * SCALE-IN
            PERFORM CMP-F
        WHEN 2 ALSO 1
            COMPUTE NOUTN = NPN
            MOVE "nufft2 double" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nufft2" USING
                BY REFERENCE PTS-D(1)
                BY VALUE NPN
                BY REFERENCE VAL-D(1)
                BY VALUE NVN
                BY VALUE SIGNV
                BY VALUE EPS-D
                BY REFERENCE OUT-D(1)
                BY VALUE NOUTN
                BY REFERENCE SCR(1:1)
                BY VALUE NSCR
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-11 * SCALE-IN
            PERFORM CMP-D
            MOVE "nudft2_direct" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nudft2_direct" USING
                BY REFERENCE PTS-D(1)
                BY VALUE NPN
                BY REFERENCE VAL-D(1)
                BY VALUE NVN
                BY VALUE SIGNV
                BY REFERENCE OUT-D(1)
                BY VALUE NOUTN
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-9 * SCALE-IN
            PERFORM CMP-D
            MOVE "nufft2 float" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nufft2_f32" USING
                BY REFERENCE PTS-F(1)
                BY VALUE NPN
                BY REFERENCE VAL-F(1)
                BY VALUE NVN
                BY VALUE SIGNV
                BY VALUE EPS-F
                BY REFERENCE OUT-F(1)
                BY VALUE NOUTN
                BY REFERENCE SCR(1:1)
                BY VALUE NSCR
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-4 * SCALE-IN
            PERFORM CMP-F
        WHEN 1 ALSO 2
            COMPUTE NOUTN = S1 * S2
            MOVE "nufft1_2d double" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nufft1_2d" USING
                BY REFERENCE PTS-D(1)
                BY VALUE NPN
                BY REFERENCE VAL-D(1)
                BY VALUE NVN
                BY REFERENCE SHP(1)
                BY VALUE SIGNV
                BY VALUE EPS-D
                BY REFERENCE OUT-D(1)
                BY VALUE NOUTN
                BY REFERENCE SCR(1:1)
                BY VALUE NSCR
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-11 * SCALE-IN
            PERFORM CMP-D
            MOVE "nufft1_2d float" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nufft1_2d_f32" USING
                BY REFERENCE PTS-F(1)
                BY VALUE NPN
                BY REFERENCE VAL-F(1)
                BY VALUE NVN
                BY REFERENCE SHP(1)
                BY VALUE SIGNV
                BY VALUE EPS-F
                BY REFERENCE OUT-F(1)
                BY VALUE NOUTN
                BY REFERENCE SCR(1:1)
                BY VALUE NSCR
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-4 * SCALE-IN
            PERFORM CMP-F
        WHEN 2 ALSO 2
            COMPUTE NOUTN = NPN
            MOVE "nufft2_2d double" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nufft2_2d" USING
                BY REFERENCE PTS-D(1)
                BY VALUE NPN
                BY REFERENCE VAL-D(1)
                BY VALUE NVN
                BY REFERENCE SHP(1)
                BY VALUE SIGNV
                BY VALUE EPS-D
                BY REFERENCE OUT-D(1)
                BY VALUE NOUTN
                BY REFERENCE SCR(1:1)
                BY VALUE NSCR
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-11 * SCALE-IN
            PERFORM CMP-D
            MOVE "nufft2_2d float" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nufft2_2d_f32" USING
                BY REFERENCE PTS-F(1)
                BY VALUE NPN
                BY REFERENCE VAL-F(1)
                BY VALUE NVN
                BY REFERENCE SHP(1)
                BY VALUE SIGNV
                BY VALUE EPS-F
                BY REFERENCE OUT-F(1)
                BY VALUE NOUTN
                BY REFERENCE SCR(1:1)
                BY VALUE NSCR
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-4 * SCALE-IN
            PERFORM CMP-F
        WHEN 1 ALSO 3
            COMPUTE NOUTN = S1 * S2 * S3
            MOVE "nufft1_3d double" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nufft1_3d" USING
                BY REFERENCE PTS-D(1)
                BY VALUE NPN
                BY REFERENCE VAL-D(1)
                BY VALUE NVN
                BY REFERENCE SHP(1)
                BY VALUE SIGNV
                BY VALUE EPS-D
                BY REFERENCE OUT-D(1)
                BY VALUE NOUTN
                BY REFERENCE SCR(1:1)
                BY VALUE NSCR
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-11 * SCALE-IN
            PERFORM CMP-D
            MOVE "nufft1_3d float" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nufft1_3d_f32" USING
                BY REFERENCE PTS-F(1)
                BY VALUE NPN
                BY REFERENCE VAL-F(1)
                BY VALUE NVN
                BY REFERENCE SHP(1)
                BY VALUE SIGNV
                BY VALUE EPS-F
                BY REFERENCE OUT-F(1)
                BY VALUE NOUTN
                BY REFERENCE SCR(1:1)
                BY VALUE NSCR
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-4 * SCALE-IN
            PERFORM CMP-F
        WHEN 2 ALSO 3
            COMPUTE NOUTN = NPN
            MOVE "nufft2_3d double" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nufft2_3d" USING
                BY REFERENCE PTS-D(1)
                BY VALUE NPN
                BY REFERENCE VAL-D(1)
                BY VALUE NVN
                BY REFERENCE SHP(1)
                BY VALUE SIGNV
                BY VALUE EPS-D
                BY REFERENCE OUT-D(1)
                BY VALUE NOUTN
                BY REFERENCE SCR(1:1)
                BY VALUE NSCR
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-11 * SCALE-IN
            PERFORM CMP-D
            MOVE "nufft2_3d float" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nufft2_3d_f32" USING
                BY REFERENCE PTS-F(1)
                BY VALUE NPN
                BY REFERENCE VAL-F(1)
                BY VALUE NVN
                BY REFERENCE SHP(1)
                BY VALUE SIGNV
                BY VALUE EPS-F
                BY REFERENCE OUT-F(1)
                BY VALUE NOUTN
                BY REFERENCE SCR(1:1)
                BY VALUE NSCR
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-4 * SCALE-IN
            PERFORM CMP-F
        WHEN 3 ALSO 1
            COMPUTE NOUTN = NTN
            MOVE "nufft3_1d double" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nufft3_scratch_len_1d" USING
                BY REFERENCE PTS-D(1)
                BY VALUE NPN
                BY REFERENCE TGT-D(1)
                BY VALUE NTN
                BY VALUE EPS-D
                BY REFERENCE NSCR
                BY REFERENCE ERR
                RETURNING ST
            CALL "rm_nufft_nufft3_1d" USING
                BY REFERENCE PTS-D(1)
                BY VALUE NPN
                BY REFERENCE VAL-D(1)
                BY VALUE NVN
                BY REFERENCE TGT-D(1)
                BY VALUE NTN
                BY VALUE SIGNV
                BY VALUE EPS-D
                BY REFERENCE OUT-D(1)
                BY VALUE NOUTN
                BY REFERENCE SCR(1:1)
                BY VALUE NSCR
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-11 * SCALE-IN
            PERFORM CMP-D
            MOVE "nufft3_1d float" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nufft3_scratch_len_1d_f32" USING
                BY REFERENCE PTS-F(1)
                BY VALUE NPN
                BY REFERENCE TGT-F(1)
                BY VALUE NTN
                BY VALUE EPS-F
                BY REFERENCE NSCR
                BY REFERENCE ERR
                RETURNING ST
            CALL "rm_nufft_nufft3_1d_f32" USING
                BY REFERENCE PTS-F(1)
                BY VALUE NPN
                BY REFERENCE VAL-F(1)
                BY VALUE NVN
                BY REFERENCE TGT-F(1)
                BY VALUE NTN
                BY VALUE SIGNV
                BY VALUE EPS-F
                BY REFERENCE OUT-F(1)
                BY VALUE NOUTN
                BY REFERENCE SCR(1:1)
                BY VALUE NSCR
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-4 * SCALE-IN
            PERFORM CMP-F
        WHEN 3 ALSO 2
            COMPUTE NOUTN = NTN
            MOVE "nufft3_2d double" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nufft3_scratch_len_2d" USING
                BY REFERENCE PTS-D(1)
                BY VALUE NPN
                BY REFERENCE TGT-D(1)
                BY VALUE NTN
                BY VALUE EPS-D
                BY REFERENCE NSCR
                BY REFERENCE ERR
                RETURNING ST
            CALL "rm_nufft_nufft3_2d" USING
                BY REFERENCE PTS-D(1)
                BY VALUE NPN
                BY REFERENCE VAL-D(1)
                BY VALUE NVN
                BY REFERENCE TGT-D(1)
                BY VALUE NTN
                BY VALUE SIGNV
                BY VALUE EPS-D
                BY REFERENCE OUT-D(1)
                BY VALUE NOUTN
                BY REFERENCE SCR(1:1)
                BY VALUE NSCR
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-11 * SCALE-IN
            PERFORM CMP-D
            MOVE "nufft3_2d float" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nufft3_scratch_len_2d_f32" USING
                BY REFERENCE PTS-F(1)
                BY VALUE NPN
                BY REFERENCE TGT-F(1)
                BY VALUE NTN
                BY VALUE EPS-F
                BY REFERENCE NSCR
                BY REFERENCE ERR
                RETURNING ST
            CALL "rm_nufft_nufft3_2d_f32" USING
                BY REFERENCE PTS-F(1)
                BY VALUE NPN
                BY REFERENCE VAL-F(1)
                BY VALUE NVN
                BY REFERENCE TGT-F(1)
                BY VALUE NTN
                BY VALUE SIGNV
                BY VALUE EPS-F
                BY REFERENCE OUT-F(1)
                BY VALUE NOUTN
                BY REFERENCE SCR(1:1)
                BY VALUE NSCR
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-4 * SCALE-IN
            PERFORM CMP-F
        WHEN 3 ALSO 3
            COMPUTE NOUTN = NTN
            MOVE "nufft3_3d double" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nufft3_scratch_len_3d" USING
                BY REFERENCE PTS-D(1)
                BY VALUE NPN
                BY REFERENCE TGT-D(1)
                BY VALUE NTN
                BY VALUE EPS-D
                BY REFERENCE NSCR
                BY REFERENCE ERR
                RETURNING ST
            CALL "rm_nufft_nufft3_3d" USING
                BY REFERENCE PTS-D(1)
                BY VALUE NPN
                BY REFERENCE VAL-D(1)
                BY VALUE NVN
                BY REFERENCE TGT-D(1)
                BY VALUE NTN
                BY VALUE SIGNV
                BY VALUE EPS-D
                BY REFERENCE OUT-D(1)
                BY VALUE NOUTN
                BY REFERENCE SCR(1:1)
                BY VALUE NSCR
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-11 * SCALE-IN
            PERFORM CMP-D
            MOVE "nufft3_3d float" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nufft3_scratch_len_3d_f32" USING
                BY REFERENCE PTS-F(1)
                BY VALUE NPN
                BY REFERENCE TGT-F(1)
                BY VALUE NTN
                BY VALUE EPS-F
                BY REFERENCE NSCR
                BY REFERENCE ERR
                RETURNING ST
            CALL "rm_nufft_nufft3_3d_f32" USING
                BY REFERENCE PTS-F(1)
                BY VALUE NPN
                BY REFERENCE VAL-F(1)
                BY VALUE NVN
                BY REFERENCE TGT-F(1)
                BY VALUE NTN
                BY VALUE SIGNV
                BY VALUE EPS-F
                BY REFERENCE OUT-F(1)
                BY VALUE NOUTN
                BY REFERENCE SCR(1:1)
                BY VALUE NSCR
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-4 * SCALE-IN
            PERFORM CMP-F
        WHEN 4 ALSO 1
            MOVE S1 TO NOUTN
            MOVE "nufft1_u double" TO CMP-NAME
            PERFORM CLEAR-OUT
            CALL "rm_nufft_nufft1_u" USING
                BY REFERENCE PTS-D(1)
                BY VALUE NPN
                BY REFERENCE VAL-D(1)
                BY VALUE NVN
                BY REFERENCE SDV-D(1)
                BY VALUE NSDN
                BY REFERENCE SPT-D(1)
                BY VALUE NSPN
                BY VALUE SIGNV
                BY VALUE EPS-D
                BY REFERENCE OUT-D(1)
                BY VALUE NOUTN
                BY REFERENCE VAR-D(1)
                BY VALUE NOUTN
                BY REFERENCE SCR(1:1)
                BY VALUE NSCR
                BY REFERENCE ERR
                RETURNING ST
            COMPUTE TOL = 1.0E-11 * SCALE-IN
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
