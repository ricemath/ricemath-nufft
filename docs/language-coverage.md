# Language coverage

Each language folder has each function of the C header `capi/include/ricemath_nufft.h`.
`tools/check_language_functions.py` checks this, and `tools/gate.sh` runs it. The tool reads the
function names from the header and compares them with the source of each folder (not the README
files; `cobol/` is the one case where the README counts, because a COBOL program calls the C
function by its own name).

## Naming rules

The rules are in one table in the tool (`FOLD`, `ENDING_SPELLINGS`, `EXTRA_PREFIXES`).

- The prefix `rm_nufft_` is removed. Case and `_` do not count.
- A form with an uncertainty (`_u`) is compared apart from the plain form: the plain name does not stand for it.
- Python, WebAssembly, R and Excel have one function for each dimension and for the `_u` form (the
  uncertainty is an optional argument). Go, Java, C#, Fortran, MATLAB, Perl and Ada use the same name for
  `_f32` with a 32-bit type. The tool then wants the marker (`std_strengths`, `f32`) in the source.
- Perl, Go, Ada, Python, WebAssembly, R and Excel take the dimension of `nufft3` and of the scratch length as an argument.

## Exceptions

One table: language, function, other name or reason. "Not written yet" is not a reason and fails the
check. An entry for a function that is there fails the check too.

| language | function | other name or reason |
|---|---|---|
| r | nudft1_direct_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nudft1_direct_u_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nudft2_direct_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | scratch_len_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft1_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft2_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft1_u_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft2_u_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | polar_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | grid_scratch_len_2d_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft1_2d_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft2_2d_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft1_2d_u_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft2_2d_u_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | grid_scratch_len_3d_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft1_3d_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft2_3d_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft1_3d_u_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft2_3d_u_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft3_scratch_len_1d_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft3_1d_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft3_1d_u_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft3_scratch_len_2d_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft3_2d_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft3_2d_u_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft3_scratch_len_3d_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft3_3d_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft3_3d_u_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft1_batch_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft2_batch_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft1_batch_u_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft2_batch_u_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| excel | nudft1_direct_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nudft1_direct_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nudft2_direct_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | scratch_len_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft1_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft2_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft1_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft2_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | polar_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | grid_scratch_len_2d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft1_2d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft2_2d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft1_2d_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft2_2d_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | grid_scratch_len_3d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft1_3d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft2_3d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft1_3d_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft2_3d_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft3_scratch_len_1d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft3_1d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft3_1d_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft3_scratch_len_2d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft3_2d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft3_2d_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft3_scratch_len_3d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft3_3d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft3_3d_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft1_batch_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft2_batch_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft1_batch_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel | nufft2_batch_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nudft1_direct_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nudft1_direct_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nudft2_direct_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | scratch_len_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft1_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft2_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft1_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft2_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | polar_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | grid_scratch_len_2d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft1_2d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft2_2d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft1_2d_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft2_2d_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | grid_scratch_len_3d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft1_3d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft2_3d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft1_3d_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft2_3d_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft3_scratch_len_1d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft3_1d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft3_1d_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft3_scratch_len_2d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft3_2d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft3_2d_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft3_scratch_len_3d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft3_3d_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft3_3d_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft1_batch_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft2_batch_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft1_batch_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
| excel-xll | nufft2_batch_u_f32 | A cell number is a 64-bit double: the sheet has no 32-bit type, so the `_f32` form has no meaning |
