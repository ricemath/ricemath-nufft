*> Made from capi/include/ricemath_nufft.h by cobol/tools/gen_cobol.py. Do not edit.
*> The error detail of every function (rm_nufft_error). Pass it BY REFERENCE; the last argument.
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
