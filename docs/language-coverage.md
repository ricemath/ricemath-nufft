# Language coverage

Each language folder has each function of the C header `capi/include/ricemath_nufft.h`. A function that
a language does not have is in the table below with its reason, or in the list of gaps that other tasks write.
`tools/check_language_functions.py` checks this, and `tools/gate.sh` runs it. The tool reads the
function names from the header and compares them with the source of each folder (not the README
files; `cobol/` is the one case where the README counts, because a COBOL program calls the C
function by its own name).

## Naming rules

The rules are in `tools/check_language_functions.py`.

- The start `rm_nufft_` is removed from the C name. Case and `_` do not count.
- A form with an uncertainty (`_u`), a propagation (`_propagate`) or a 32-bit type (`_f32`) can have
  another spelling in a language (`uncertain`, `propagated`, `f32`, `single`). The tool knows these spellings.
- Helper functions (status, error text, scratch length, settings) are not compared.
- Python, WebAssembly, R and Excel have one function for each dimension and for the `_u` form (the
  uncertainty is an optional argument). Go, Java, C#, Fortran, MATLAB, Perl and Ada use the same name for
  `_f32` with a 32-bit type.

## Gaps

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.

Each file has one function name per line, sorted. A language with no gap has no file.
The lists only become shorter. The command takes away functions that are now there.
The check fails when a listed function is written and its line stays.
The command leaves the bytes of each unchanged language file intact.

## Exceptions

One table: language, function, other name or reason. "Not written yet" is not a reason and fails the
check. An entry for a function that is there fails the check too.

| language | function | other name or reason |
|---|---|---|
| ada | grid_scratch_len_2d | the name is Ricemath_Nufft.Grid.Nufft_Grid_Scratch_Len |
| ada | grid_scratch_len_3d | the name is Ricemath_Nufft.Grid.Nufft_Grid_Scratch_Len |
| ada | nufft3_1d | the name is Ricemath_Nufft.Targets.Nufft3 |
| ada | nufft3_1d_u | the name is Ricemath_Nufft.Targets.Nufft3_U |
| ada | nufft3_2d | the name is Ricemath_Nufft.Targets.Nufft3 |
| ada | nufft3_2d_u | the name is Ricemath_Nufft.Targets.Nufft3_U |
| ada | nufft3_3d | the name is Ricemath_Nufft.Targets.Nufft3 |
| ada | nufft3_3d_u | the name is Ricemath_Nufft.Targets.Nufft3_U |
| ada | nufft3_scratch_len_1d | the name is Ricemath_Nufft.Targets.Nufft3_Scratch_Len |
| ada | nufft3_scratch_len_2d | the name is Ricemath_Nufft.Targets.Nufft3_Scratch_Len |
| ada | nufft3_scratch_len_3d | the name is Ricemath_Nufft.Targets.Nufft3_Scratch_Len |
| go | nufft3_1d | the name is Nufft3 |
| go | nufft3_1d_u | the name is Nufft3U |
| go | nufft3_2d | the name is Nufft3 |
| go | nufft3_2d_u | the name is Nufft3U |
| go | nufft3_3d | the name is Nufft3 |
| go | nufft3_3d_u | the name is Nufft3U |
| go | nufft3_scratch_len_1d | the name is Nufft3ScratchLen |
| go | nufft3_scratch_len_2d | the name is Nufft3ScratchLen |
| go | nufft3_scratch_len_3d | the name is Nufft3ScratchLen |
| r | nudft1_direct_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nudft1_direct_u_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nudft2_direct_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft1_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft2_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft1_u_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
| r | nufft2_u_f32 | R has no 32-bit number type: a numeric vector holds 64-bit doubles, so the `_f32` form has no meaning |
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

The C scalar number forms are scratch-length helpers. The helper rule excludes them.
Other language forms come with their own tasks.
