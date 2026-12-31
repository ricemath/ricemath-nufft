# RiceMath NUFFT for Ada

The packages are generic over `type Real is digits <>`.
Instantiate them with `Float` or `Long_Float`.
Functions return errors as values.
The caller provides output and scratch arrays.

See [the Ada guide](../docs/ada.md) for installation, calls, errors and examples.

## Shared names for C functions

Ada uses the array shape to select the number of dimensions.
These C functions already have the following Ada names.
Instantiate the generic package before calling a function.

| C function without its prefix | Ada package and function | Dimensions |
|---|---|---|
| `grid_scratch_len_2d` | `Ricemath_Nufft.Grid.Nufft_Grid_Scratch_Len` | Two shape items |
| `grid_scratch_len_3d` | `Ricemath_Nufft.Grid.Nufft_Grid_Scratch_Len` | Three shape items |
| `nufft3_1d` | `Ricemath_Nufft.Targets.Nufft3` | One point and target column |
| `nufft3_1d_u` | `Ricemath_Nufft.Targets.Nufft3_U` | One point and target column |
| `nufft3_2d` | `Ricemath_Nufft.Targets.Nufft3` | Two point and target columns |
| `nufft3_2d_u` | `Ricemath_Nufft.Targets.Nufft3_U` | Two point and target columns |
| `nufft3_3d` | `Ricemath_Nufft.Targets.Nufft3` | Three point and target columns |
| `nufft3_3d_u` | `Ricemath_Nufft.Targets.Nufft3_U` | Three point and target columns |
| `nufft3_scratch_len_1d` | `Ricemath_Nufft.Targets.Nufft3_Scratch_Len` | One point and target column |
| `nufft3_scratch_len_2d` | `Ricemath_Nufft.Targets.Nufft3_Scratch_Len` | Two point and target columns |
| `nufft3_scratch_len_3d` | `Ricemath_Nufft.Targets.Nufft3_Scratch_Len` | Three point and target columns |

`Nufft_Grid_Scratch_Len` returns the scratch count for a tensor grid.
`Nufft3_Scratch_Len` returns the scratch count for arbitrary targets.
`Nufft3` computes the values at those targets.
`Nufft3_U` also propagates strength and position uncertainties.

## Tests

`tests/src/ricemath_nufft_grid_tests.adb` replays tensor grid fixtures in two
and three dimensions. It calls `Nufft_Grid_Scratch_Len` for each grid.
`tests/src/ricemath_nufft_targets_tests.adb` replays target fixtures in one,
two and three dimensions. It calls `Nufft3_Scratch_Len` for each transform.
It also checks `Nufft3_U` in each dimension, zero uncertainties, finite
differences, invalid inputs and degenerate shapes.
Both suites run with `Float` and `Long_Float`.

From the repository root, build and run the AUnit tests:

```sh
gprbuild -q -P ada/tests/tests.gpr -XRICEMATH_OBJ_DIR="$PWD/target/ada/tests"
target/ada/tests/run_tests
```
