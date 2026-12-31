# Excel Office.js add-in

The add-in uses the namespace `NUFFT`. See [the Excel guide](../docs/excel.md)
for arguments, errors, installation and examples.

## Shared function names

The C dimension-specific functions use these Excel names. No extra wrapper is needed.

| C function              | Excel name                     | Dimension input         |
| ----------------------- | ------------------------------ | ----------------------- |
| `grid_scratch_len_2d`   | `NUFFT.NUFFT_GRID_SCRATCH_LEN` | shape has two entries   |
| `grid_scratch_len_3d`   | `NUFFT.NUFFT_GRID_SCRATCH_LEN` | shape has three entries |
| `nufft3_1d`             | `NUFFT.NUFFT3`                 | dimension is 1          |
| `nufft3_1d_u`           | `NUFFT.NUFFT3_u`               | dimension is 1          |
| `nufft3_2d`             | `NUFFT.NUFFT3`                 | dimension is 2          |
| `nufft3_2d_u`           | `NUFFT.NUFFT3_u`               | dimension is 2          |
| `nufft3_3d`             | `NUFFT.NUFFT3`                 | dimension is 3          |
| `nufft3_3d_u`           | `NUFFT.NUFFT3_u`               | dimension is 3          |
| `nufft3_scratch_len_1d` | `NUFFT.NUFFT3_SCRATCH_LEN`     | dimension is 1          |
| `nufft3_scratch_len_2d` | `NUFFT.NUFFT3_SCRATCH_LEN`     | dimension is 2          |
| `nufft3_scratch_len_3d` | `NUFFT.NUFFT3_SCRATCH_LEN`     | dimension is 3          |

The uncertain form returns five columns: real, imaginary, variance of real,
variance of imaginary and covariance. Scratch lengths count complex values.
The replay test uses the generated fixture rows in `tests/fixtures/values.tsv`.
It checks all three type 3 dimensions and both grid dimensions against the wasm wrapper.
